//! Module library: the folder of imported modules plus the bundled one.
//!
//! ```text
//! <config>/modules/<id>.json   imported modules, stored as validated format 2 JSON
//! <config>/active-module       id of the module to load at startup
//! ```
//!
//! Import accepts format 2 JSON, format 1 JSON, and v1 `.schelm` ZIP files
//! (only `module.json` is read from the archive).

use std::io::Read;
use std::path::{Path, PathBuf};

use vfd_core::{Module, ModuleError};

use crate::BUNDLED_MODULE;

/// Largest file accepted on import.
pub const MAX_IMPORT_BYTES: usize = 4 * 1024 * 1024;
pub const BUILTIN_ID: &str = "phosphor.flight-deck";

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error(transparent)]
    Module(#[from] ModuleError),
    #[error("file is larger than 4 MB")]
    TooLarge,
    #[error("not a module: {0}")]
    NotAModule(String),
    #[error("module {0:?} not found")]
    NotFound(String),
    #[error("the built-in module cannot be deleted")]
    Builtin,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ModuleInfo {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub pages: Vec<String>,
    pub controls: usize,
    pub builtin: bool,
}

impl ModuleInfo {
    fn of(m: &Module, builtin: bool) -> Self {
        ModuleInfo {
            id: m.id.clone(),
            name: m.name.clone(),
            author: m.author.clone(),
            version: m.version.clone(),
            pages: m.pages.iter().map(|p| p.short.clone()).collect(),
            controls: m.controls().count(),
            builtin,
        }
    }
}

pub struct Library {
    dir: PathBuf,
    active_file: PathBuf,
}

/// Ids become file names, so keep them boring.
pub fn safe_id(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { "module".into() } else { s.chars().take(64).collect() }
}

pub fn builtin() -> Module {
    Module::from_json(BUNDLED_MODULE).expect("bundled module is valid")
}

/// Parse an uploaded file: JSON (format 1 or 2) or a `.schelm` ZIP.
pub fn parse_upload(bytes: &[u8]) -> Result<Module, LibraryError> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(LibraryError::TooLarge);
    }
    if bytes.starts_with(b"PK\x03\x04") {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .map_err(|e| LibraryError::NotAModule(e.to_string()))?;
        let mut entry = zip
            .by_name("module.json")
            .map_err(|_| LibraryError::NotAModule("archive has no module.json".into()))?;
        if entry.size() as usize > MAX_IMPORT_BYTES {
            return Err(LibraryError::TooLarge);
        }
        let mut text = String::new();
        entry
            .by_ref()
            .take(MAX_IMPORT_BYTES as u64)
            .read_to_string(&mut text)
            .map_err(|e| LibraryError::NotAModule(e.to_string()))?;
        return Ok(Module::from_json(&text)?);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| LibraryError::NotAModule("not UTF-8 text".into()))?;
    Ok(Module::from_json(text.trim_start_matches('\u{feff}'))?)
}

impl Library {
    pub fn open(config_dir: &Path) -> std::io::Result<Self> {
        let dir = config_dir.join("modules");
        std::fs::create_dir_all(&dir)?;
        Ok(Library { dir, active_file: config_dir.join("active-module") })
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{}.json", safe_id(id)))
    }

    pub fn list(&self) -> Vec<ModuleInfo> {
        let mut out = vec![ModuleInfo::of(&builtin(), true)];
        let mut found: Vec<ModuleInfo> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| std::fs::read_to_string(e.path()).ok())
            .filter_map(|t| Module::from_json(&t).ok())
            .filter(|m| m.id != BUILTIN_ID && m.id != safe_id(BUILTIN_ID))
            .map(|m| ModuleInfo::of(&m, false))
            .collect();
        found.sort_by_key(|m| m.name.to_lowercase());
        out.extend(found);
        out
    }

    pub fn get(&self, id: &str) -> Result<Module, LibraryError> {
        if id == BUILTIN_ID {
            return Ok(builtin());
        }
        let text = std::fs::read_to_string(self.path(id)).map_err(|_| LibraryError::NotFound(id.into()))?;
        Ok(Module::from_json(&text)?)
    }

    /// Validate and store. A module with the same id is replaced; the
    /// built-in id is renamed so the bundled panel always stays available.
    pub fn import(&self, bytes: &[u8]) -> Result<ModuleInfo, LibraryError> {
        let mut m = parse_upload(bytes)?;
        m.id = safe_id(&m.id);
        if m.id == safe_id(BUILTIN_ID) {
            m.id = format!("{}-copy", m.id);
        }
        self.save(&m)?;
        Ok(ModuleInfo::of(&m, false))
    }

    pub fn save(&self, m: &Module) -> Result<(), LibraryError> {
        m.validate()?;
        if m.id == BUILTIN_ID || m.id == safe_id(BUILTIN_ID) {
            return Err(LibraryError::Builtin);
        }
        let text = serde_json::to_string_pretty(m).expect("serialisable");
        let tmp = self.dir.join(format!(".{}.tmp", safe_id(&m.id)));
        std::fs::write(&tmp, text)?;
        std::fs::rename(tmp, self.path(&m.id))?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), LibraryError> {
        if id == BUILTIN_ID {
            return Err(LibraryError::Builtin);
        }
        std::fs::remove_file(self.path(id)).map_err(|_| LibraryError::NotFound(id.into()))?;
        if self.active_id() == id {
            let _ = std::fs::remove_file(&self.active_file);
        }
        Ok(())
    }

    pub fn export(&self, id: &str) -> Result<String, LibraryError> {
        Ok(serde_json::to_string_pretty(&self.get(id)?).expect("serialisable"))
    }

    pub fn active_id(&self) -> String {
        std::fs::read_to_string(&self.active_file)
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| BUILTIN_ID.into())
    }

    /// The module to load at startup. Falls back to the built-in one.
    pub fn active(&self) -> Module {
        self.get(&self.active_id()).unwrap_or_else(|_| builtin())
    }

    pub fn set_active(&self, id: &str) -> Result<Module, LibraryError> {
        let m = self.get(id)?;
        std::fs::write(&self.active_file, &m.id)?;
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small(id: &str) -> String {
        let mut m = builtin();
        m.id = id.into();
        m.name = format!("Test {id}");
        serde_json::to_string(&m).unwrap()
    }

    #[test]
    fn import_list_activate_delete() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path()).unwrap();
        assert_eq!(lib.list().len(), 1);
        let info = lib.import(small("My Panel!").as_bytes()).unwrap();
        assert_eq!(info.id, "my-panel");
        assert_eq!(lib.list().len(), 2);
        lib.set_active("my-panel").unwrap();
        assert_eq!(lib.active().name, "Test My Panel!");
        lib.delete("my-panel").unwrap();
        assert_eq!(lib.active().id, BUILTIN_ID);
        assert!(matches!(lib.delete(BUILTIN_ID), Err(LibraryError::Builtin)));
    }

    #[test]
    fn builtin_id_is_never_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path()).unwrap();
        let info = lib.import(small(BUILTIN_ID).as_bytes()).unwrap();
        assert_eq!(info.id, "phosphor-flight-deck-copy");
    }

    #[test]
    fn path_traversal_ids_are_flattened() {
        assert_eq!(safe_id("../../etc/passwd"), "etc-passwd");
        assert_eq!(safe_id(""), "module");
    }

    #[test]
    fn schelm_zip_is_read() {
        use std::io::Write;
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            z.start_file("module.json", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(small("zipped").as_bytes()).unwrap();
            z.finish().unwrap();
        }
        let m = parse_upload(buf.get_ref()).unwrap();
        assert_eq!(m.id, "zipped");
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(parse_upload(b"PK\x03\x04nope").is_err());
        assert!(parse_upload(b"{\"format\":9}").is_err());
        assert!(parse_upload(&[0xff, 0xfe]).is_err());
    }
}
