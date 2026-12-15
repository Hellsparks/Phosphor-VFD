//! Telemetry schema, read from the player's own `StarCitizen.exe`.
//!
//! The game embeds its protobuf `FileDescriptorProto`s in the executable. We
//! find the ones under `sc/game/telemetry/`, decode them and build a
//! descriptor pool. Nothing CIG-made is shipped with Phosphor VFD; the result
//! is cached in the config folder per exe (size + modified time).

use std::path::{Path, PathBuf};

use prost::Message;
use prost_reflect::DescriptorPool;
use prost_types::{FileDescriptorProto, FileDescriptorSet};

pub const PREFIX: &[u8] = b"sc/game/telemetry/";
pub const SERVICE: &str = "sc.game.telemetry.v1.GameTelemetryService";
pub const CHANNELS: &[&str] = &["LIVE", "PTU", "HOTFIX", "EPTU", "TECH-PREVIEW"];

#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    #[error("StarCitizen.exe not found (looked in: {0})")]
    NoExe(String),
    #[error("no telemetry schema in {0}; this build may not include the telemetry service")]
    NotInExe(PathBuf),
    #[error("schema is incomplete: {0}")]
    Invalid(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

/// Valid FileDescriptorProto fields and their wire types.
fn fdp_wire_type(field: u64) -> Option<u64> {
    match field {
        1..=9 | 12 | 15 => Some(2),
        10 | 11 | 14 => Some(0),
        _ => None,
    }
}

fn varint(b: &[u8], mut i: usize) -> Option<(u64, usize)> {
    let mut r = 0u64;
    let mut shift = 0;
    loop {
        let c = *b.get(i)?;
        i += 1;
        r |= ((c & 0x7f) as u64) << shift;
        if c & 0x80 == 0 {
            return Some((r, i));
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

/// Walk wire-format fields that are valid for a FileDescriptorProto and
/// return where they end. The embedded descriptor has no length prefix.
fn walk(b: &[u8], start: usize) -> usize {
    let (mut i, mut last) = (start, start);
    while i < b.len() {
        let Some((tag, j)) = varint(b, i) else { break };
        let (field, wt) = (tag >> 3, tag & 7);
        if fdp_wire_type(field) != Some(wt) {
            break;
        }
        let next = if wt == 0 {
            match varint(b, j) {
                Some((_, k)) => k,
                None => break,
            }
        } else {
            match varint(b, j) {
                Some((len, k)) if k + len as usize <= b.len() => k + len as usize,
                _ => break,
            }
        };
        i = next;
        last = next;
    }
    last
}

/// Find every telemetry FileDescriptorProto in a blob (an exe).
pub fn extract(blob: &[u8]) -> Vec<FileDescriptorProto> {
    let mut found: Vec<(String, Vec<u8>)> = Vec::new();
    for pos in memchr::memmem::find_iter(blob, PREFIX) {
        // A descriptor starts with 0x0A <len varint> <name>.
        for back in [2usize, 3] {
            let Some(s) = pos.checked_sub(back) else {
                continue;
            };
            if blob[s] != 0x0a {
                continue;
            }
            match varint(blob, s + 1) {
                Some((_, j)) if j == pos => {}
                _ => continue,
            }
            let end = walk(blob, s);
            let bytes = &blob[s..end];
            let Ok(fd) = FileDescriptorProto::decode(bytes) else {
                continue;
            };
            let name = fd.name().to_string();
            let useful =
                !fd.message_type.is_empty() || !fd.service.is_empty() || !fd.enum_type.is_empty();
            if !name.as_bytes().starts_with(PREFIX) || !useful {
                continue;
            }
            match found.iter_mut().find(|(n, _)| *n == name) {
                Some((_, b)) if b.len() >= bytes.len() => {}
                Some((_, b)) => *b = bytes.to_vec(),
                None => found.push((name, bytes.to_vec())),
            }
        }
    }
    found
        .into_iter()
        .filter_map(|(_, b)| FileDescriptorProto::decode(b.as_slice()).ok())
        .collect()
}

pub fn pool_from(files: Vec<FileDescriptorProto>) -> Result<DescriptorPool, SchemaError> {
    let mut pool = DescriptorPool::new();
    pool.add_file_descriptor_protos(files)
        .map_err(|e| SchemaError::Invalid(e.to_string()))?;
    if pool.get_service_by_name(SERVICE).is_none() {
        return Err(SchemaError::Invalid(format!("{SERVICE} missing")));
    }
    Ok(pool)
}

/// Where Star Citizen usually lives: Windows installs, and Wine prefixes on Linux.
pub fn install_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::var_os("SC_DIR") {
        v.push(PathBuf::from(d));
    }
    const RSI: &str = "Roberts Space Industries/StarCitizen";
    if cfg!(windows) {
        for drive in ["C", "D", "E", "F"] {
            v.push(PathBuf::from(format!("{drive}:/Program Files/{RSI}")));
            v.push(PathBuf::from(format!("{drive}:/{RSI}")));
        }
    } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        // LUG helper default, plain Wine, Lutris, Steam/Proton style prefixes.
        for prefix in [
            "Games/star-citizen",
            ".wine",
            "Games/starcitizen",
            ".local/share/lutris/prefixes/star-citizen",
        ] {
            v.push(home.join(prefix).join("drive_c/Program Files").join(RSI));
        }
        if let Some(prefix) = std::env::var_os("WINEPREFIX") {
            v.push(
                PathBuf::from(prefix)
                    .join("drive_c/Program Files")
                    .join(RSI),
            );
        }
    }
    v
}

/// Newest `StarCitizen.exe` across install folders and channels.
pub fn find_exe() -> Result<PathBuf, SchemaError> {
    let dirs = install_candidates();
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for d in &dirs {
        for ch in CHANNELS {
            let exe = d.join(ch).join("Bin64/StarCitizen.exe");
            if let Ok(m) = exe.metadata().and_then(|m| m.modified()) {
                if best.as_ref().is_none_or(|(t, _)| m > *t) {
                    best = Some((m, exe));
                }
            }
        }
    }
    best.map(|(_, p)| p).ok_or_else(|| {
        SchemaError::NoExe(
            dirs.iter()
                .map(|d| d.display().to_string())
                .collect::<Vec<_>>()
                .join(", "),
        )
    })
}

fn cache_key(exe: &Path) -> std::io::Result<String> {
    let m = exe.metadata()?;
    let t = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(format!("{}-{t}", m.len()))
}

/// Load the schema for `exe`, extracting and caching it on first use.
pub fn load(exe: &Path, cache_dir: &Path) -> Result<DescriptorPool, SchemaError> {
    let cache = cache_dir.join(format!("schema-{}.pb", cache_key(exe)?));
    if let Ok(bytes) = std::fs::read(&cache) {
        if let Ok(set) = FileDescriptorSet::decode(bytes.as_slice()) {
            if let Ok(pool) = pool_from(set.file) {
                return Ok(pool);
            }
        }
    }
    tracing::info!("reading telemetry schema from {}", exe.display());
    let blob = std::fs::read(exe)?;
    let files = extract(&blob);
    if files.is_empty() {
        return Err(SchemaError::NotInExe(exe.to_path_buf()));
    }
    let pool = pool_from(files.clone())?;
    let _ = std::fs::create_dir_all(cache_dir);
    let _ = std::fs::write(&cache, FileDescriptorSet { file: files }.encode_to_vec());
    Ok(pool)
}
