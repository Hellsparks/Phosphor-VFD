//! MCP tools and prompts.

use std::path::PathBuf;

use base64::Engine;
use serde_json::{json, Value};
use vfd_core::{Module, ModuleInfo};
use vfd_server::library::{self, BUILTIN_ID};

use crate::{components, edit, lint, render, sc, Ctx};

pub const GUIDE: &str = include_str!("guide.md");

pub const INSTRUCTIONS: &str = "Phosphor VFD builds touch cockpit panels (modules) for Star Citizen \
and other sims. Use these tools to list, create, edit, preview, import and export modules, push them \
live to the running host, and write a Star Citizen control profile. Call `guide` once before writing \
a module. To recreate a picture of an in-game screen, follow the guide's recreation steps and compare \
with `render_page`.";

fn text(s: impl Into<String>) -> Value {
    json!({"content":[{"type":"text","text":s.into()}]})
}

fn fail(s: impl Into<String>) -> Value {
    json!({"content":[{"type":"text","text":s.into()}],"isError":true})
}

fn pretty(v: &impl serde::Serialize) -> String {
    serde_json::to_string_pretty(v).expect("serialisable")
}

fn str_arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str()).filter(|s| !s.is_empty())
}

fn bool_arg(a: &Value, k: &str) -> bool {
    a.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn schema(props: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":props,"required":required})
}

pub fn list() -> Value {
    let module_id = json!({"type":"string","description":"Module id from list_modules"});
    json!([
        {"name":"guide","title":"Module authoring guide",
         "description":"The module format, control kinds, layout rules, game signals, Star Citizen binding fields and the step-by-step for recreating a picture of an in-game screen. Read once before writing a module.",
         "inputSchema":schema(json!({}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"list_modules","title":"List modules",
         "description":"Modules in the host's library, which one is active, and whether the host is running.",
         "inputSchema":schema(json!({}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"get_module","title":"Get module",
         "description":"Full JSON of a module, plus lint warnings.",
         "inputSchema":schema(json!({"id":module_id}),&["id"]),"annotations":{"readOnlyHint":true}},
        {"name":"save_module","title":"Create or replace a module",
         "description":"Validate and store a whole module (format 2 JSON object). Missing format, ids and page short labels are filled in. A module with the same id is replaced. activate=true also loads it on every connected panel right away (or at the next host start if the host is not running). dry_run=true only validates and returns warnings. Unbound controls get free joystick outputs unless auto_assign=false.",
         "inputSchema":schema(json!({"module":{"type":"object","description":"The module JSON"},"activate":{"type":"boolean"},"dry_run":{"type":"boolean"},
            "auto_assign":{"type":"boolean","description":"Give unbound controls free joystick buttons/axes/hat first (default true)"}}),&["module"])},
        {"name":"edit_module","title":"Edit a module",
         "description":"Apply operations to a stored module, validate the result and save it. Ops (field \"op\"): set_meta {id,name,author,version,skin}; add_page {page,index}; update_page {page,patch}; remove_page {page}; set_controls {page,controls}; add_control {page,control}; update_control {id,patch} (merge patch; output/feedback/dirs/sc/rect are replaced whole, null removes); remove_control {id}; move_control {id,to_page,rect}; auto_assign {first_button} (free joystick buttons, axes and a hat for every unbound control). `page` is a page id, its short label or its index. The built-in module cannot be changed; pass save_as to edit a copy.",
         "inputSchema":schema(json!({"id":module_id,"ops":{"type":"array","items":{"type":"object"}},
            "save_as":{"type":"string","description":"Store the result under this new id (and keep the original)"},
            "activate":{"type":"boolean"},"dry_run":{"type":"boolean"},
            "auto_assign":{"type":"boolean","description":"Bind unbound controls to free outputs after the ops (default true)"}}),&["id","ops"])},
        {"name":"delete_module","title":"Delete a module",
         "description":"Remove a module from the library. The built-in one cannot be deleted.",
         "inputSchema":schema(json!({"id":module_id}),&["id"]),"annotations":{"destructiveHint":true}},
        {"name":"import_module","title":"Import a module",
         "description":"Import a module file (format 2 or 1 JSON, or a v1 .schelm zip) or a component file (.vfdc.json) from a path on this computer, or JSON text, into the library. Components a module file carries are stored too.",
         "inputSchema":schema(json!({"path":{"type":"string"},"json":{"type":"string"},"activate":{"type":"boolean"}}),&[])},
        {"name":"export_module","title":"Export a module",
         "description":"Module JSON to share; written to `path` when given (a folder gets <id>.json), else returned.",
         "inputSchema":schema(json!({"id":module_id,"path":{"type":"string"}}),&["id"])},
        {"name":"render_page","title":"Preview a page",
         "description":"Draw a schematic PNG of one page (layout, kinds, labels, bindings) in a skin's colors, to compare with a reference picture. Give a stored module id or an unsaved module object.",
         "inputSchema":schema(json!({"id":module_id,"module":{"type":"object"},"page":{"type":"string","description":"Page id, short label or index; default the first"},
            "skin":{"type":"string"},"scale":{"type":"number","description":"0.25-2, default 1"},"bindings":{"type":"boolean","description":"Show outputs and SC actions, default true"},
            "svg":{"type":"boolean","description":"Also return the SVG source"}}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"sc_actions","title":"Find Star Citizen actions",
         "description":"Search known Star Citizen action names (actionmap + action), with a suggested control kind and feedback signal and where each name was seen. Words must all match, e.g. \"landing\", \"shield\", \"quantum\", \"spaceship_power\". Empty query lists all.",
         "inputSchema":schema(json!({"query":{"type":"string"}}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"export_sc_profile","title":"Write a Star Citizen control profile",
         "description":"Build a Star Citizen control profile (layout_<name>_exported.xml) that binds every control with `sc` actions to its joystick button, axis, hat or keys. js_instance is SC's joystick number for Phosphor's virtual joystick (check in game, often 1 or 2). Written to `path` when given (a folder gets the file name added); otherwise returned with the Mappings folders found on this computer.",
         "inputSchema":schema(json!({"id":module_id,"js_instance":{"type":"integer","minimum":1,"maximum":8},
            "profile_name":{"type":"string"},"path":{"type":"string"}}),&["id"])},
        {"name":"list_signals","title":"Game signals",
         "description":"Feedback signal names. live=true also asks the running host for what the game sends right now (the host may ask to approve \"Claude (MCP)\" the first time).",
         "inputSchema":schema(json!({"live":{"type":"boolean"}}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"test_output","title":"Fire an output (bind helper)",
         "description":"Ask the running host to fire an output after a delay, e.g. to bind it in the game's keybinding screen: {\"out\":\"joy_button\",\"button\":12}, delay_ms 3000.",
         "inputSchema":schema(json!({"output":{"type":"object"},"delay_ms":{"type":"integer","minimum":0,"maximum":10000}}),&["output"])},
        {"name":"save_component","title":"Create or replace a runtime component",
         "description":"Write a runtime component: an ES module (`js`, default export `(def, ctx) => ({el, set?, signal?})`) and optional `css`, stored in the host's components folder. Panels load it with no rebuild or install; a control uses it with kind \"custom\" and component \"<name>\". reload=true (default) re-sends the active module so connected panels pick up the change now. Read `component_guide` with file \"runtime\" first.",
         "inputSchema":schema(json!({"name":{"type":"string","description":"a-z, 0-9, - and _"},"js":{"type":"string"},
            "css":{"type":"string","description":"Optional. Empty string removes the stylesheet; omit to keep it."},
            "reload":{"type":"boolean"}}),&["name","js"])},
        {"name":"list_components","title":"List runtime components",
         "description":"Runtime components in the host's components folder.",
         "inputSchema":schema(json!({}),&[]),"annotations":{"readOnlyHint":true}},
        {"name":"get_component","title":"Get a runtime component",
         "description":"Source of a runtime component (js and css).",
         "inputSchema":schema(json!({"name":{"type":"string"}}),&["name"]),"annotations":{"readOnlyHint":true}},
        {"name":"export_component","title":"Export a runtime component",
         "description":"A component as a shareable file (<name>.vfdc.json, kind \"phosphor-component\"); written to `path` when given (a folder gets the file name), else returned. import_module imports these files too. Exported modules already carry the components they use.",
         "inputSchema":schema(json!({"name":{"type":"string"},"path":{"type":"string"}}),&["name"])},
        {"name":"delete_component","title":"Delete a runtime component",
         "description":"Remove a runtime component's files. Controls that use it show an error box.",
         "inputSchema":schema(json!({"name":{"type":"string"}}),&["name"]),"annotations":{"destructiveHint":true}},
        {"name":"component_guide","title":"Component (control kind) guide",
         "description":"How to add or change a control kind, skin or token, with the existing source files. No file: the guide and the file list. With file (e.g. \"toggle.ts\", \"lamp.css\", \"skins.css\"): that source.",
         "inputSchema":schema(json!({"file":{"type":"string"}}),&[]),"annotations":{"readOnlyHint":true}},
    ])
}

pub fn call(ctx: &Ctx, name: &str, a: &Value) -> Value {
    let r = match name {
        "guide" => Ok(text(GUIDE)),
        "list_modules" => list_modules(ctx),
        "get_module" => get_module(ctx, a),
        "save_module" => save_module(ctx, a),
        "edit_module" => edit_module(ctx, a),
        "delete_module" => delete_module(ctx, a),
        "import_module" => import_module(ctx, a),
        "export_module" => export_module(ctx, a),
        "render_page" => render_page(ctx, a),
        "sc_actions" => sc_actions(a),
        "export_sc_profile" => export_sc_profile(ctx, a),
        "list_signals" => list_signals(ctx, a),
        "test_output" => test_output(ctx, a),
        "component_guide" => component_guide(a),
        "save_component" => save_component(ctx, a),
        "export_component" => export_component(ctx, a),
        "list_components" => Ok(text(pretty(&ctx.library.list_components()))),
        "get_component" => get_component(ctx, a),
        "delete_component" => delete_component(ctx, a),
        other => Err(format!("unknown tool {other:?}")),
    };
    r.unwrap_or_else(fail)
}

type R = Result<Value, String>;

fn list_modules(ctx: &Ctx) -> R {
    let active = ctx.library.active_id();
    let mods: Vec<Value> = ctx
        .library
        .list()
        .into_iter()
        .map(|m: ModuleInfo| {
            json!({"id":m.id,"name":m.name,"author":m.author,"version":m.version,"pages":m.pages,
                   "controls":m.controls,"builtin":m.builtin,"active":m.id==active})
        })
        .collect();
    Ok(text(pretty(&json!({
        "modules": mods,
        "library": ctx.dir.join("modules"),
        "host_running": ctx.host().running(),
    }))))
}

fn get_module(ctx: &Ctx, a: &Value) -> R {
    let id = str_arg(a, "id").ok_or("id is required")?;
    let m = ctx.library.get(id).map_err(|e| e.to_string())?;
    let warnings = lint::lint(&m);
    Ok(text(format!(
        "{}\n\nwarnings: {}",
        pretty(&m),
        if warnings.is_empty() {
            "none".into()
        } else {
            pretty(&warnings)
        }
    )))
}

/// Outputs this module uses for a different game action than itself or
/// another stored module does.
fn conflicts(ctx: &Ctx, m: &Module) -> Vec<String> {
    use std::collections::HashMap;
    let pairs = |m: &Module| -> Vec<(String, String, String)> {
        m.controls()
            .filter_map(|c| serde_json::to_value(c).ok())
            .flat_map(|c| {
                let id = c["id"].as_str().unwrap_or("?").to_string();
                crate::buttons::bindings(&c)
                    .into_iter()
                    .filter_map(move |(o, a)| Some((crate::buttons::key(&o)?, a, id.clone())))
            })
            .collect()
    };
    let mut seen: HashMap<String, (String, String)> = HashMap::new();
    let mut out = Vec::new();
    for (k, a, id) in pairs(m) {
        match seen.get(&k) {
            Some((a2, id2)) if *a2 != a => {
                out.push(format!("{id}: {k} also fires {a2} ({id2}) in this module"))
            }
            _ => {
                seen.insert(k, (a, id));
            }
        }
    }
    // the built-in example predates the button plan; it is not part of a setup
    for info in ctx.library.list() {
        if info.id == m.id || info.builtin {
            continue;
        }
        let Ok(other) = ctx.library.get(&info.id) else {
            continue;
        };
        for (k, a2, _) in pairs(&other) {
            if let Some((a, id)) = seen.get(&k) {
                if *a != a2 {
                    out.push(format!(
                        "{id}: {k} fires {a2} in module {}; Star Citizen can bind one action per output",
                        info.id
                    ));
                }
            }
        }
    }
    out
}

/// Save, then activate (live when the host runs). Returns a report.
fn store(ctx: &Ctx, m: &mut Module, activate: bool, dry_run: bool) -> Result<String, String> {
    m.id = library::safe_id(&m.id);
    let mut warnings = lint::lint(m);
    let have: Vec<String> = ctx
        .library
        .list_components()
        .into_iter()
        .map(|c| c.name)
        .collect();
    warnings.extend(conflicts(ctx, m));
    for c in m.controls() {
        if let Some(name) = c.component.as_deref() {
            if !have.iter().any(|h| h == name) && !m.components.contains_key(name) {
                warnings.push(format!(
                    "{}: component {name:?} is not in the components folder yet (save_component)",
                    c.id
                ));
            }
        }
    }
    let warn = if warnings.is_empty() {
        "no warnings".to_string()
    } else {
        format!("warnings:\n- {}", warnings.join("\n- "))
    };
    let stats = format!(
        "{} ({}): {} pages, {} controls",
        m.name,
        m.id,
        m.pages.len(),
        m.controls().count()
    );
    if dry_run {
        return Ok(format!("valid: {stats}\n{warn}"));
    }
    if m.id == library::safe_id(BUILTIN_ID) || m.id == BUILTIN_ID {
        return Err("that is the built-in module's id; give the module a new id".into());
    }
    ctx.library.save(m).map_err(|e| e.to_string())?;
    let mut report = format!("saved {stats}\n{warn}");
    if activate {
        let host = ctx.host();
        if host.running() {
            match host.connect().and_then(|mut s| {
                let r = s.save(m, true);
                s.close();
                r
            }) {
                Ok(_) => report.push_str("\nactivated: it is on every connected panel now"),
                Err(e) => {
                    ctx.library.set_active(&m.id).map_err(|e| e.to_string())?;
                    report.push_str(&format!(
                        "\nset active for the next host start; live push failed: {e}"
                    ));
                }
            }
        } else {
            ctx.library.set_active(&m.id).map_err(|e| e.to_string())?;
            report.push_str("\nset active; the host is not running, panels get it when it starts");
        }
    }
    Ok(report)
}

fn save_module(ctx: &Ctx, a: &Value) -> R {
    let mut v = a.get("module").cloned().ok_or("module is required")?;
    if let Value::String(s) = &v {
        v = serde_json::from_str(s).map_err(|e| format!("module is not JSON: {e}"))?;
    }
    edit::normalize_module(&mut v);
    let mut note = String::new();
    if a.get("auto_assign")
        .and_then(|x| x.as_bool())
        .unwrap_or(true)
    {
        note = edit::auto_assign(&mut v, 1)? + "\n";
    }
    let mut m = edit::finish(&v)?;
    let report = store(ctx, &mut m, bool_arg(a, "activate"), bool_arg(a, "dry_run"))?;
    Ok(text(format!("{note}{report}")))
}

fn edit_module(ctx: &Ctx, a: &Value) -> R {
    let id = str_arg(a, "id").ok_or("id is required")?;
    let ops = a
        .get("ops")
        .and_then(|o| o.as_array())
        .ok_or("ops must be an array")?;
    let m = ctx.library.get(id).map_err(|e| e.to_string())?;
    let mut v = serde_json::to_value(&m).expect("serialisable");
    let mut notes = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        notes.push(edit::apply(&mut v, op).map_err(|e| format!("op {i}: {e}\nnothing was saved"))?);
    }
    if a.get("auto_assign")
        .and_then(|x| x.as_bool())
        .unwrap_or(true)
        && !ops
            .iter()
            .any(|o| o.get("op").and_then(|x| x.as_str()) == Some("auto_assign"))
    {
        notes.push(edit::auto_assign(&mut v, 1)?);
    }
    if let Some(new_id) = str_arg(a, "save_as") {
        v["id"] = json!(new_id);
    }
    let mut out = edit::finish(&v).map_err(|e| format!("{e}\nnothing was saved"))?;
    if out.id == BUILTIN_ID && !bool_arg(a, "dry_run") {
        return Err("the built-in module cannot be changed; pass save_as with a new id".into());
    }
    let report = store(
        ctx,
        &mut out,
        bool_arg(a, "activate"),
        bool_arg(a, "dry_run"),
    )?;
    Ok(text(format!("{}\n{report}", notes.join("\n"))))
}

fn delete_module(ctx: &Ctx, a: &Value) -> R {
    let id = str_arg(a, "id").ok_or("id is required")?;
    ctx.library.delete(id).map_err(|e| e.to_string())?;
    Ok(text(format!("deleted {id}")))
}

fn import_module(ctx: &Ctx, a: &Value) -> R {
    let bytes = match (str_arg(a, "path"), str_arg(a, "json")) {
        (Some(p), _) => std::fs::read(p).map_err(|e| format!("{p}: {e}"))?,
        (None, Some(j)) => j.as_bytes().to_vec(),
        _ => return Err("give path or json".into()),
    };
    let info = match ctx.library.import_any(&bytes).map_err(|e| e.to_string())? {
        library::Imported::Module(info) => info,
        library::Imported::Component { name } => {
            return Ok(text(format!(
                "imported component {name}; use it with kind \"custom\", component \"{name}\""
            )))
        }
    };
    let mut m = ctx.library.get(&info.id).map_err(|e| e.to_string())?;
    let report = store(ctx, &mut m, bool_arg(a, "activate"), false)?;
    Ok(text(format!("imported as {}\n{report}", info.id)))
}

fn out_path(p: &str, file: &str) -> PathBuf {
    let p = PathBuf::from(p);
    if p.is_dir() {
        p.join(file)
    } else {
        p
    }
}

fn export_module(ctx: &Ctx, a: &Value) -> R {
    let id = str_arg(a, "id").ok_or("id is required")?;
    let json = ctx.library.export(id).map_err(|e| e.to_string())?;
    match str_arg(a, "path") {
        Some(p) => {
            let path = out_path(p, &format!("{}.json", library::safe_id(id)));
            std::fs::write(&path, json).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(text(format!("wrote {}", path.display())))
        }
        None => Ok(text(json)),
    }
}

fn find_page<'a>(m: &'a Module, page: Option<&str>) -> Result<&'a vfd_core::Page, String> {
    let Some(page) = page else {
        return m.pages.first().ok_or("module has no pages".into());
    };
    m.pages
        .iter()
        .find(|p| p.id == page || p.short.eq_ignore_ascii_case(page))
        .or_else(|| page.parse::<usize>().ok().and_then(|i| m.pages.get(i)))
        .ok_or_else(|| {
            format!(
                "no page {page:?}; pages: {}",
                m.pages
                    .iter()
                    .map(|p| p.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

fn render_page(ctx: &Ctx, a: &Value) -> R {
    let m = match (a.get("module"), str_arg(a, "id")) {
        (Some(v), _) => {
            let mut v = v.clone();
            edit::normalize_module(&mut v);
            edit::finish(&v)?
        }
        (None, Some(id)) => ctx.library.get(id).map_err(|e| e.to_string())?,
        _ => ctx.library.active(),
    };
    let page = find_page(&m, str_arg(a, "page"))?;
    let skin = str_arg(a, "skin").or(m.skin.as_deref()).unwrap_or("");
    let bindings = a.get("bindings").and_then(|b| b.as_bool()).unwrap_or(true);
    let svg = render::svg(page, skin, bindings);
    let scale = a.get("scale").and_then(|s| s.as_f64()).unwrap_or(1.0) as f32;
    let png = render::png(&svg, scale)?;
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    let mut content = vec![
        json!({"type":"image","data":data,"mimeType":"image/png"}),
        json!({"type":"text","text":format!(
            "{} / page {} ({}), canvas {}x{}, {} controls, skin {}. Schematic: amber = hold or warn; small text = output and first SC action.",
            m.name, page.id, page.short, page.canvas.w, page.canvas.h, page.controls.len(),
            if skin.is_empty() { "default" } else { skin })}),
    ];
    if bool_arg(a, "svg") {
        content.push(json!({"type":"text","text":svg}));
    }
    Ok(json!({"content":content}))
}

fn sc_actions(a: &Value) -> R {
    let q = str_arg(a, "query").unwrap_or("");
    let found = sc::search(q);
    let sources: Vec<String> = sc::SOURCES
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect();
    Ok(text(format!(
        "{}\n\n\"seen\" codes:\n{}\nAny other action name works too; this list is not complete. Check names in game after loading the profile.",
        pretty(&found),
        sources.join("\n")
    )))
}

/// Mappings folders of Star Citizen installs found on this computer.
pub fn mappings_dirs() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for d in ["C", "D", "E", "F"] {
        roots.push(PathBuf::from(format!(
            r"{d}:\Program Files\Roberts Space Industries\StarCitizen"
        )));
        roots.push(PathBuf::from(format!(
            r"{d}:\Roberts Space Industries\StarCitizen"
        )));
    }
    if let Some(h) = std::env::var_os("HOME").map(PathBuf::from) {
        for prefix in [
            "Games/star-citizen",
            "Games/star-citizen/prefix",
            ".wine",
            "Games/StarCitizen",
        ] {
            roots.push(
                h.join(prefix)
                    .join("drive_c/Program Files/Roberts Space Industries/StarCitizen"),
            );
        }
    }
    let mut out = Vec::new();
    for r in roots {
        for ch in ["LIVE", "PTU", "EPTU", "TECH-PREVIEW", "HOTFIX"] {
            let d = r.join(ch).join("USER/Client/0/Controls/Mappings");
            if d.is_dir() {
                out.push(d);
            } else if r.join(ch).join("USER").is_dir() {
                out.push(d); // created on first export from the game; safe to create
            }
        }
    }
    out
}

fn export_sc_profile(ctx: &Ctx, a: &Value) -> R {
    let id = str_arg(a, "id").ok_or("id is required")?;
    let m = ctx.library.get(id).map_err(|e| e.to_string())?;
    let js = a
        .get("js_instance")
        .and_then(|j| j.as_u64())
        .unwrap_or(1)
        .clamp(1, 8) as u8;
    let name = str_arg(a, "profile_name")
        .map(library::safe_id)
        .unwrap_or_else(|| format!("phosphor_{}", library::safe_id(&m.id)))
        .replace('-', "_");
    let p = sc::profile(&m, &name, js);
    let file = format!("layout_{name}_exported.xml");
    let notes = if p.notes.is_empty() {
        String::new()
    } else {
        format!("\nnotes:\n- {}", p.notes.join("\n- "))
    };
    let how = "Load it in Star Citizen: Options > Keybindings > Control Profiles, pick it (apply to the joystick that is Phosphor's virtual stick), or in the console: pp_rebindkeys ".to_string() + &file;
    match str_arg(a, "path") {
        Some(path) => {
            let path = out_path(path, &file);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&path, &p.xml).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(text(format!(
                "wrote {} ({} bindings, joystick js{js})\n{how}{notes}",
                path.display(),
                p.bound
            )))
        }
        None => {
            let dirs: Vec<String> = mappings_dirs()
                .iter()
                .map(|d| d.display().to_string())
                .collect();
            Ok(text(format!(
                "{}\n{} bindings, joystick js{js}. Save as {file}{}\n{how}{notes}",
                p.xml,
                p.bound,
                if dirs.is_empty() {
                    " in StarCitizen/LIVE/USER/Client/0/Controls/Mappings (no install found here; pass path to write it)".to_string()
                } else {
                    format!(" in one of: {} (pass path to write it)", dirs.join(" | "))
                }
            )))
        }
    }
}

pub const KNOWN_SIGNALS: &[&str] = &[
    "gear",
    "vtol",
    "landed",
    "lights",
    "mode",
    "mode.spooled",
    "hull",
    "shield",
    "shield.0",
    "shield.1",
    "shield.2",
    "shield.3",
    "speed",
    "fuel",
    "qfuel",
    "heading",
    "vspeed",
    "g",
    "altitude",
    "radar",
    "boost",
    "boost.output",
    "boost.reserve",
    "boost.critical",
    "power.powerplants",
    "power.engines",
    "power.weapons",
    "power.coolers",
    "power.life_support",
    "power.gravity_generators",
    "power.sensors",
    "power.shield_generators",
    "power.shield_emitters",
    "ifcs.coupled",
    "ifcs.esp",
    "ifcs.gsafe",
    "ifcs.cruise",
    "ifcs.limiter",
    "ifcs.proximity",
    "ifcs.gravity",
    "ifcs.stability",
    "ann.pwr",
    "ann.wpn",
    "ann.thr",
    "ann.shld",
    "ann.cool",
    "ann.qdrv",
    "ann.radr",
    "ann.prox",
    "ann.hit",
    "ann.misl",
    "decoy",
    "noise",
    "health",
    "oxygen",
    "seat",
    "in_ship",
    "seated",
    "ship",
];

fn list_signals(ctx: &Ctx, a: &Value) -> R {
    let mut out = json!({"known": KNOWN_SIGNALS});
    if bool_arg(a, "live") {
        match ctx.host().connect() {
            Ok(s) => {
                out["game"] = s.welcome.get("game").cloned().unwrap_or(Value::Null);
                out["live"] = s.welcome.get("signals").cloned().unwrap_or(json!({}));
                s.close();
            }
            Err(e) => out["live_error"] = json!(e),
        }
    }
    Ok(text(pretty(&out)))
}

fn test_output(ctx: &Ctx, a: &Value) -> R {
    let output = a.get("output").cloned().ok_or("output is required")?;
    let parsed: vfd_core::Output =
        serde_json::from_value(output.clone()).map_err(|e| format!("bad output: {e}"))?;
    let delay = a
        .get("delay_ms")
        .and_then(|d| d.as_u64())
        .unwrap_or(0)
        .min(10_000) as u32;
    let mut s = ctx.host().connect()?;
    s.test(&output, delay)?;
    std::thread::sleep(std::time::Duration::from_millis(200));
    s.close();
    Ok(text(format!(
        "the host fires {} in {:.1} s",
        parsed.short_label(),
        delay as f32 / 1000.0
    )))
}

fn save_component(ctx: &Ctx, a: &Value) -> R {
    let name = str_arg(a, "name").ok_or("name is required")?;
    let js = a
        .get("js")
        .and_then(|v| v.as_str())
        .ok_or("js is required")?;
    if !js.contains("export default") {
        return Err("js must be an ES module with `export default (def, ctx) => ({ el })`".into());
    }
    let css = a.get("css").and_then(|v| v.as_str());
    ctx.library
        .save_component(name, js, css)
        .map_err(|e| e.to_string())?;
    let mut report = format!(
        "saved component {name} ({} bytes js{}) in {}",
        js.len(),
        css.map(|c| format!(", {} bytes css", c.len()))
            .unwrap_or_default(),
        ctx.library.components_dir().display()
    );
    let users: Vec<String> = ctx
        .library
        .list()
        .into_iter()
        .filter_map(|i| ctx.library.get(&i.id).ok())
        .filter(|m| m.controls().any(|c| c.component.as_deref() == Some(name)))
        .map(|m| m.id)
        .collect();
    if !users.is_empty() {
        report.push_str(&format!(
            "
used by: {}",
            users.join(", ")
        ));
    }
    if a.get("reload").and_then(|v| v.as_bool()).unwrap_or(true) {
        let host = ctx.host();
        let active = ctx.library.active();
        let uses = active
            .controls()
            .any(|c| c.component.as_deref() == Some(name));
        if host.running() && uses {
            match host.connect().and_then(|mut s| {
                let r = s.save(&active, true);
                s.close();
                r
            }) {
                Ok(_) => report.push_str(
                    "
reloaded: connected panels load the new version now",
                ),
                Err(e) => report.push_str(&format!(
                    "
not reloaded ({e}); panels get it on their next module load"
                )),
            }
        }
    }
    Ok(text(report))
}

fn export_component(ctx: &Ctx, a: &Value) -> R {
    let name = str_arg(a, "name").ok_or("name is required")?;
    let json = ctx
        .library
        .export_component(name)
        .map_err(|e| e.to_string())?;
    match str_arg(a, "path") {
        Some(p) => {
            let path = out_path(p, &format!("{name}.vfdc.json"));
            std::fs::write(&path, json).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(text(format!("wrote {}", path.display())))
        }
        None => Ok(text(json)),
    }
}

fn delete_component(ctx: &Ctx, a: &Value) -> R {
    let name = str_arg(a, "name").ok_or("name is required")?;
    ctx.library
        .delete_component(name)
        .map_err(|e| e.to_string())?;
    Ok(text(format!("deleted component {name}")))
}

fn get_component(ctx: &Ctx, a: &Value) -> R {
    let name = str_arg(a, "name").ok_or("name is required")?;
    let js = ctx
        .library
        .component_file(&format!("{name}.js"))
        .ok_or_else(|| format!("no component {name:?}"))?;
    let css = ctx.library.component_file(&format!("{name}.css"));
    Ok(text(format!(
        "// {name}.js\n{}\n\n/* {name}.css */\n{}",
        String::from_utf8_lossy(&js),
        css.map(|c| String::from_utf8_lossy(&c).into_owned())
            .unwrap_or_else(|| "(none)".into())
    )))
}

fn component_guide(a: &Value) -> R {
    match str_arg(a, "file") {
        Some(f) => components::get(f)
            .map(text)
            .ok_or_else(|| format!("no file {f:?}; call without file for the list")),
        None => {
            let files: Vec<&str> = components::SOURCES.iter().map(|(p, _)| *p).collect();
            Ok(text(format!(
                "{}\n\n{}\n\n## Built-in kinds (repository, needs a rebuild)\n\n{}\n\n## Embedded sources (component_guide file=...)\n{}\n\nThese are the sources this server was built from. Edit the repository copy, then rebuild the panel and the host.",
                "**New controls: write a runtime component first** (`component_guide` file \"runtime\", then `save_component`). It needs no rebuild or install.",
                components::RUNTIME,
                components::SKILL,
                files.join("\n")
            )))
        }
    }
}

pub fn prompts() -> Value {
    json!([
        {"name":"recreate_view","title":"Recreate a screen as a panel",
         "description":"Turn a picture of an in-game screen, MFD or cockpit panel into a Phosphor VFD module with Star Citizen bindings.",
         "arguments":[{"name":"notes","description":"What the picture shows, ship, wishes (attach the picture in the chat)","required":false},
                      {"name":"id","description":"Module id to create or update","required":false}]},
        {"name":"new_component","title":"Design a new control kind",
         "description":"Plan and build a control kind the panel does not have yet.",
         "arguments":[{"name":"what","description":"What the control should do and look like","required":true}]}
    ])
}

pub fn prompt(name: &str, a: &Value) -> Option<Value> {
    let arg = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let body = match name {
        "recreate_view" => format!(
            "Recreate the attached picture as a Phosphor VFD module{}.\nNotes: {}\n\n\
             Steps: call guide; list the picture's groups and elements; build the module on a 10 px grid \
             (save_module dry_run first); find actions with sc_actions and fill `sc` and `feedback`; \
             auto_assign buttons; render_page and compare with the picture, fix differences; save with \
             activate=true; offer export_sc_profile. Tell me which elements had no good kind.",
            {
                let id = arg("id");
                if id.is_empty() { String::new() } else { format!(" with id {id}") }
            },
            arg("notes")
        ),
        "new_component" => format!(
            "I want a new Phosphor VFD control: {}\n\nCall component_guide, read the closest existing control's \
             TypeScript and CSS, then propose the kind name, its JSON fields, its states and how it binds. \
             Then implement it in the repository following the guide's checklist and run the checks.",
            arg("what")
        ),
        _ => return None,
    };
    Some(
        json!({"description":name,"messages":[{"role":"user","content":{"type":"text","text":body}}]}),
    )
}
