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

pub use vfd_core::ModuleInfo;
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

pub struct Library {
    dir: PathBuf,
    active_file: PathBuf,
}

/// Ids become file names, so keep them boring.
pub fn safe_id(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "module".into()
    } else {
        s.chars().take(64).collect()
    }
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
    let text = std::str::from_utf8(bytes)
        .map_err(|_| LibraryError::NotAModule("not UTF-8 text".into()))?;
    Ok(Module::from_json(text.trim_start_matches('\u{feff}'))?)
}

impl Library {
    pub fn open(config_dir: &Path) -> std::io::Result<Self> {
        let dir = config_dir.join("modules");
        std::fs::create_dir_all(&dir)?;
        Ok(Library {
            dir,
            active_file: config_dir.join("active-module"),
        })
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
        let text = std::fs::read_to_string(self.path(id))
            .map_err(|_| LibraryError::NotFound(id.into()))?;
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
        // components carried in the file go to the components folder
        for (name, c) in &m.components {
            self.save_component(name, &c.js, Some(&c.css))?;
        }
        let mut bare;
        let m = if m.components.is_empty() {
            m
        } else {
            bare = m.clone();
            bare.components.clear();
            &bare
        };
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

    /// Module JSON to share, with the runtime components it uses inside.
    pub fn export(&self, id: &str) -> Result<String, LibraryError> {
        let mut m = self.get(id)?;
        for name in m
            .controls()
            .filter_map(|c| c.component.clone())
            .collect::<Vec<_>>()
        {
            if let Some(js) = self.component_file(&format!("{name}.js")) {
                let css = self
                    .component_file(&format!("{name}.css"))
                    .map(|c| String::from_utf8_lossy(&c).into_owned())
                    .unwrap_or_default();
                m.components.insert(
                    name,
                    vfd_core::module::ComponentSource {
                        js: String::from_utf8_lossy(&js).into_owned(),
                        css,
                    },
                );
            }
        }
        Ok(serde_json::to_string_pretty(&m).expect("serialisable"))
    }

    /// Import a module file or a component file (`kind: "phosphor-component"`).
    pub fn import_any(&self, bytes: &[u8]) -> Result<Imported, LibraryError> {
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err(LibraryError::TooLarge);
        }
        if let Some(b) = std::str::from_utf8(bytes)
            .ok()
            .and_then(|t| {
                serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok()
            })
            .filter(|v| {
                v.get("kind").and_then(|k| k.as_str())
                    == Some(vfd_core::module::COMPONENT_BUNDLE_KIND)
            })
        {
            let b: vfd_core::module::ComponentBundle = serde_json::from_value(b)
                .map_err(|e| LibraryError::NotAModule(format!("component file: {e}")))?;
            b.check()?;
            self.save_component(&b.name, &b.js, Some(&b.css))?;
            return Ok(Imported::Component { name: b.name });
        }
        self.import(bytes).map(Imported::Module)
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
            z.start_file("module.json", zip::write::SimpleFileOptions::default())
                .unwrap();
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

/// A runtime component: `components/<name>.js` and optional `<name>.css`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ComponentInfo {
    pub name: String,
    pub css: bool,
    pub bytes: u64,
}

pub use vfd_core::module::MAX_COMPONENT_BYTES;

/// What `import_any` stored.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Imported {
    Module(ModuleInfo),
    Component { name: String },
}

impl Library {
    /// Where runtime components live, next to `modules/`.
    pub fn components_dir(&self) -> PathBuf {
        self.dir
            .parent()
            .map(|p| p.join("components"))
            .unwrap_or_else(|| PathBuf::from("components"))
    }

    pub fn list_components(&self) -> Vec<ComponentInfo> {
        let dir = self.components_dir();
        let mut out: Vec<ComponentInfo> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_stem()?.to_str()?.to_string();
                (p.extension()? == "js" && vfd_core::module::is_component_name(&name)).then(|| {
                    ComponentInfo {
                        css: dir.join(format!("{name}.css")).exists(),
                        bytes: e.metadata().map(|m| m.len()).unwrap_or(0),
                        name,
                    }
                })
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    /// Read `<name>.js` or `<name>.css`.
    pub fn component_file(&self, file: &str) -> Option<Vec<u8>> {
        let (name, ext) = file.rsplit_once('.')?;
        if !vfd_core::module::is_component_name(name) || !matches!(ext, "js" | "css") {
            return None;
        }
        std::fs::read(self.components_dir().join(file)).ok()
    }

    /// Write a component. `css` None leaves an existing stylesheet alone;
    /// an empty string removes it.
    pub fn save_component(
        &self,
        name: &str,
        js: &str,
        css: Option<&str>,
    ) -> Result<(), LibraryError> {
        if !vfd_core::module::is_component_name(name) {
            return Err(LibraryError::NotAModule(
                "component name must be 1-48 characters of a-z, 0-9, - and _".into(),
            ));
        }
        if js.len() > MAX_COMPONENT_BYTES || css.is_some_and(|c| c.len() > MAX_COMPONENT_BYTES) {
            return Err(LibraryError::TooLarge);
        }
        let dir = self.components_dir();
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join(format!("{name}.js")), js)?;
        match css {
            Some("") => {
                let _ = std::fs::remove_file(dir.join(format!("{name}.css")));
            }
            Some(c) => std::fs::write(dir.join(format!("{name}.css")), c)?,
            None => {}
        }
        Ok(())
    }

    /// A component as a shareable file (`<name>.vfdc.json`).
    pub fn export_component(&self, name: &str) -> Result<String, LibraryError> {
        let js = self
            .component_file(&format!("{name}.js"))
            .ok_or_else(|| LibraryError::NotFound(name.into()))?;
        let css = self
            .component_file(&format!("{name}.css"))
            .map(|c| String::from_utf8_lossy(&c).into_owned())
            .unwrap_or_default();
        let b = vfd_core::module::ComponentBundle {
            kind: vfd_core::module::COMPONENT_BUNDLE_KIND.into(),
            format: 1,
            name: name.into(),
            author: String::new(),
            version: String::new(),
            description: String::new(),
            js: String::from_utf8_lossy(&js).into_owned(),
            css,
        };
        Ok(serde_json::to_string_pretty(&b).expect("serialisable"))
    }

    pub fn delete_component(&self, name: &str) -> Result<(), LibraryError> {
        if !vfd_core::module::is_component_name(name) {
            return Err(LibraryError::NotFound(name.into()));
        }
        let dir = self.components_dir();
        let js = dir.join(format!("{name}.js"));
        if !js.exists() {
            return Err(LibraryError::NotFound(name.into()));
        }
        std::fs::remove_file(js)?;
        let _ = std::fs::remove_file(dir.join(format!("{name}.css")));
        Ok(())
    }
}

#[cfg(test)]
mod component_tests {
    use super::*;

    #[test]
    fn components_round_trip_and_reject_bad_names() {
        let tmp = std::env::temp_dir().join(format!("vfd-comp-{}", std::process::id()));
        let lib = Library::open(&tmp).unwrap();
        lib.save_component(
            "ring",
            "export default () => ({ el: document.body })",
            Some(".r{}"),
        )
        .unwrap();
        assert_eq!(lib.list_components()[0].name, "ring");
        assert!(lib.list_components()[0].css);
        assert!(lib.component_file("ring.js").is_some());
        assert!(lib.component_file("../modules/x.js").is_none());
        assert!(lib.component_file("ring.html").is_none());
        assert!(lib.save_component("../evil", "", None).is_err());
        // a module carries its component through export and import
        let mut m = builtin();
        m.id = "uses-ring".into();
        m.pages[0].controls[0].kind = vfd_core::ControlKind::Custom;
        m.pages[0].controls[0].component = Some("ring".into());
        m.pages[0].controls[0].shape = None;
        lib.save(&m).unwrap();
        let file = lib.export("uses-ring").unwrap();
        assert!(file.contains("\"components\""));
        let shared = lib.export_component("ring").unwrap();
        lib.delete_component("ring").unwrap();
        lib.import(file.as_bytes()).unwrap();
        assert!(lib.component_file("ring.js").is_some());
        assert!(!std::fs::read_to_string(lib.path("uses-ring"))
            .unwrap()
            .contains("\"components\""));
        lib.delete_component("ring").unwrap();
        assert!(matches!(
            lib.import_any(shared.as_bytes()).unwrap(),
            Imported::Component { .. }
        ));
        assert!(lib.component_file("ring.css").is_some());
        lib.delete_component("ring").unwrap();
        assert!(lib.list_components().is_empty());
        let _ = std::fs::remove_dir_all(tmp);
    }
}
