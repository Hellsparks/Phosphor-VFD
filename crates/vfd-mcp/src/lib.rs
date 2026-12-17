//! Phosphor VFD MCP server internals. See `main.rs` for the transport.

pub mod axes;
pub mod buttons;
pub mod components;
pub mod edit;
pub mod host;
pub mod lint;
pub mod render;
pub mod sc;
pub mod tools;

use std::path::PathBuf;

use vfd_server::library::Library;

/// The host's config folder: `%APPDATA%\phosphor-vfd` on Windows,
/// `$XDG_CONFIG_HOME/phosphor-vfd` or `~/.config/phosphor-vfd` elsewhere.
/// `PHOSPHOR_VFD_CONFIG` overrides it.
pub fn config_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("PHOSPHOR_VFD_CONFIG") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("phosphor-vfd")
}

pub struct Ctx {
    pub dir: PathBuf,
    pub library: Library,
    pub port: u16,
}

impl Ctx {
    pub fn from_env() -> Ctx {
        let port = std::env::var("PHOSPHOR_VFD_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(vfd_server::DEFAULT_PORT);
        Ctx::new(config_dir(), port)
    }

    pub fn new(dir: PathBuf, port: u16) -> Ctx {
        let library = Library::open(&dir).unwrap_or_else(|e| {
            eprintln!("phosphor-vfd-mcp: cannot open {}: {e}", dir.display());
            std::process::exit(1);
        });
        Ctx { dir, library, port }
    }

    pub fn host(&self) -> host::Host {
        host::Host::new(&self.dir, self.port)
    }
}
