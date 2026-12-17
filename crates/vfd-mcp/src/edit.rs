//! Module editing on JSON: small operations an assistant can chain, applied to
//! a copy and validated as a whole at the end.

use std::collections::HashSet;

use serde_json::{json, Map, Value};
use vfd_core::{ControlKind, Module};

/// Fill in what a hand-written or AI-written module usually leaves out.
pub fn normalize_module(v: &mut Value) {
    let Some(m) = v.as_object_mut() else { return };
    m.entry("format").or_insert(json!(2));
    if !m.contains_key("id") {
        if let Some(name) = m.get("name").and_then(|n| n.as_str()) {
            let id = vfd_server::library::safe_id(name);
            m.insert("id".into(), json!(id));
        }
    }
    if let Some(pages) = m.get_mut("pages").and_then(|p| p.as_array_mut()) {
        for p in pages {
            normalize_page(p);
        }
    }
}

pub fn normalize_page(p: &mut Value) {
    let Some(p) = p.as_object_mut() else { return };
    p.entry("canvas").or_insert(json!({"w":1120,"h":640}));
    p.entry("controls").or_insert(json!([]));
    let name = p
        .get("name")
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    if !p.contains_key("id") && !name.is_empty() {
        p.insert("id".into(), json!(vfd_server::library::safe_id(&name)));
    }
    if !p.contains_key("short") && !name.is_empty() {
        let s: String = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(3)
            .collect::<String>()
            .to_uppercase();
        p.insert("short".into(), json!(s));
    }
    if let Some(cs) = p.get_mut("controls").and_then(|c| c.as_array_mut()) {
        for c in cs {
            normalize_control(c);
        }
    }
}

pub fn normalize_control(c: &mut Value) {
    let Some(c) = c.as_object_mut() else { return };
    if !c.contains_key("id") {
        let label = c.get("label").and_then(|l| l.as_str()).unwrap_or("ctl");
        c.insert("id".into(), json!(vfd_server::library::safe_id(label)));
    }
    // "out": "none" shorthand and bare strings
    if let Some(Value::String(s)) = c.get("output") {
        let s = s.clone();
        c.insert("output".into(), json!({"out": s}));
    }
    if let Some(Value::Object(dirs)) = c.get_mut("dirs") {
        for (_, d) in dirs.iter_mut() {
            if let Value::String(s) = d {
                *d = json!({"out": s.clone()});
            }
        }
    }
}

/// RFC 7396 merge patch.
pub fn merge(target: &mut Value, patch: &Value) {
    match patch {
        Value::Object(p) => {
            if !target.is_object() {
                *target = Value::Object(Map::new());
            }
            let t = target.as_object_mut().expect("object");
            for (k, v) in p {
                if v.is_null() {
                    t.remove(k);
                } else {
                    merge(t.entry(k.clone()).or_insert(Value::Null), v);
                }
            }
        }
        other => *target = other.clone(),
    }
}

fn pages_mut(m: &mut Value) -> Result<&mut Vec<Value>, String> {
    m.get_mut("pages")
        .and_then(|p| p.as_array_mut())
        .ok_or_else(|| "module has no pages array".to_string())
}

fn page_mut<'a>(m: &'a mut Value, page: &str) -> Result<&'a mut Value, String> {
    let pages = pages_mut(m)?;
    let n = pages.len();
    let idx = pages
        .iter()
        .position(|p| {
            p.get("id").and_then(|i| i.as_str()) == Some(page)
                || p.get("short")
                    .and_then(|i| i.as_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case(page))
        })
        .or_else(|| page.parse::<usize>().ok().filter(|i| *i < n))
        .ok_or_else(|| format!("no page {page:?} (use a page id, its short label or an index)"))?;
    Ok(&mut pages[idx])
}

/// (page index, control index) of a control id.
fn find_control(m: &Value, id: &str) -> Option<(usize, usize)> {
    let pages = m.get("pages")?.as_array()?;
    for (pi, p) in pages.iter().enumerate() {
        if let Some(cs) = p.get("controls").and_then(|c| c.as_array()) {
            if let Some(ci) = cs
                .iter()
                .position(|c| c.get("id").and_then(|i| i.as_str()) == Some(id))
            {
                return Some((pi, ci));
            }
        }
    }
    None
}

fn s<'a>(op: &'a Value, k: &str) -> Result<&'a str, String> {
    op.get(k).and_then(|v| v.as_str()).ok_or_else(|| {
        format!(
            "{} needs \"{k}\"",
            op.get("op").and_then(|o| o.as_str()).unwrap_or("op")
        )
    })
}

fn unique_id(m: &Value, base: &str) -> String {
    let mut taken = HashSet::new();
    for p in m
        .get("pages")
        .and_then(|p| p.as_array())
        .into_iter()
        .flatten()
    {
        for c in p
            .get("controls")
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(i) = c.get("id").and_then(|i| i.as_str()) {
                taken.insert(i.to_string());
            }
        }
    }
    if !taken.contains(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|c| !taken.contains(c))
        .expect("some id")
}

/// Apply one operation. Returns a one-line note of what changed.
pub fn apply(m: &mut Value, op: &Value) -> Result<String, String> {
    let name = op.get("op").and_then(|o| o.as_str()).unwrap_or("");
    match name {
        "set_meta" => {
            let obj = m.as_object_mut().ok_or("module is not an object")?;
            for k in ["id", "name", "author", "version", "skin"] {
                if let Some(v) = op.get(k) {
                    if v.is_null() {
                        obj.remove(k);
                    } else {
                        obj.insert(k.into(), v.clone());
                    }
                }
            }
            Ok("updated module info".into())
        }
        "add_page" => {
            let mut page = op.get("page").cloned().ok_or("add_page needs \"page\"")?;
            normalize_page(&mut page);
            let pages = pages_mut(m)?;
            let at = op
                .get("index")
                .and_then(|i| i.as_u64())
                .map(|i| (i as usize).min(pages.len()))
                .unwrap_or(pages.len());
            let id = page
                .get("id")
                .and_then(|i| i.as_str())
                .unwrap_or("?")
                .to_string();
            pages.insert(at, page);
            Ok(format!("added page {id}"))
        }
        "update_page" => {
            let page = s(op, "page")?.to_string();
            let patch = op
                .get("patch")
                .cloned()
                .ok_or("update_page needs \"patch\"")?;
            if patch.get("controls").is_some() {
                return Err("update_page cannot replace controls; use set_controls".into());
            }
            merge(page_mut(m, &page)?, &patch);
            Ok(format!("updated page {page}"))
        }
        "remove_page" => {
            let page = s(op, "page")?.to_string();
            let p = page_mut(m, &page)?.clone();
            pages_mut(m)?.retain(|x| x != &p);
            Ok(format!("removed page {page}"))
        }
        "set_controls" => {
            let page = s(op, "page")?.to_string();
            let mut controls = op
                .get("controls")
                .cloned()
                .ok_or("set_controls needs \"controls\"")?;
            for c in controls.as_array_mut().ok_or("controls must be an array")? {
                normalize_control(c);
            }
            let p = page_mut(m, &page)?;
            p["controls"] = controls;
            Ok(format!("replaced the controls of page {page}"))
        }
        "add_control" => {
            let page = s(op, "page")?.to_string();
            let mut c = op
                .get("control")
                .cloned()
                .ok_or("add_control needs \"control\"")?;
            normalize_control(&mut c);
            let base = c["id"].as_str().unwrap_or("ctl").to_string();
            let id = unique_id(m, &base);
            c["id"] = json!(id);
            let p = page_mut(m, &page)?;
            p["controls"]
                .as_array_mut()
                .ok_or("page has no controls array")?
                .push(c);
            Ok(format!("added {id} to {page}"))
        }
        "update_control" => {
            let id = s(op, "id")?.to_string();
            let patch = op
                .get("patch")
                .cloned()
                .ok_or("update_control needs \"patch\"")?;
            let (pi, ci) = find_control(m, &id).ok_or_else(|| format!("no control {id:?}"))?;
            let c = &mut m["pages"][pi]["controls"][ci];
            // Outputs and feedback are replaced whole, not merged, so a kind
            // change ({"out":"axis"} after {"out":"joy_button","button":3}) is clean.
            let mut patch = patch;
            if let Some(obj) = patch.as_object_mut() {
                for k in ["output", "feedback", "dirs", "sc", "rect"] {
                    if let Some(v) = obj.remove(k) {
                        if v.is_null() {
                            c.as_object_mut().map(|o| o.remove(k));
                        } else {
                            c[k] = v;
                        }
                    }
                }
            }
            merge(c, &patch);
            normalize_control(c);
            Ok(format!("updated {id}"))
        }
        "remove_control" => {
            let id = s(op, "id")?.to_string();
            let (pi, ci) = find_control(m, &id).ok_or_else(|| format!("no control {id:?}"))?;
            m["pages"][pi]["controls"]
                .as_array_mut()
                .expect("controls")
                .remove(ci);
            if let Some(rects) = m["pages"][pi]
                .get_mut("phone")
                .and_then(|p| p.get_mut("rects"))
                .and_then(|r| r.as_object_mut())
            {
                rects.remove(&id);
            }
            Ok(format!("removed {id}"))
        }
        "move_control" => {
            let id = s(op, "id")?.to_string();
            let to = s(op, "to_page")?.to_string();
            let (pi, ci) = find_control(m, &id).ok_or_else(|| format!("no control {id:?}"))?;
            let mut c = m["pages"][pi]["controls"]
                .as_array_mut()
                .expect("controls")
                .remove(ci);
            if let Some(r) = op.get("rect") {
                c["rect"] = r.clone();
            }
            page_mut(m, &to)?["controls"]
                .as_array_mut()
                .ok_or("page has no controls array")?
                .push(c);
            Ok(format!("moved {id} to {to}"))
        }
        "auto_assign" => auto_assign(
            m,
            op.get("first_button").and_then(|b| b.as_u64()).unwrap_or(1) as u8,
        ),
        "" => Err("each op needs an \"op\" name".into()),
        other => Err(format!("unknown op {other:?}")),
    }
}

/// Give every interactive control without an output its own joystick button
/// (hat directions for empty dpads, free axes for sliders and knobs).
pub fn auto_assign(m: &mut Value, first: u8) -> Result<String, String> {
    let mut used_buttons: HashSet<u64> = HashSet::new();
    let mut used_axes: HashSet<String> = HashSet::new();
    let mut hat_used = false;
    let outs = |c: &Value| -> Vec<Value> {
        let mut v = vec![c.get("output").cloned().unwrap_or(Value::Null)];
        if let Some(d) = c.get("dirs").and_then(|d| d.as_object()) {
            v.extend(d.values().cloned());
        }
        v
    };
    let all: Vec<Value> = m["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|p| p["controls"].as_array().cloned().unwrap_or_default())
        .collect();
    for c in &all {
        for o in outs(c) {
            match o.get("out").and_then(|x| x.as_str()) {
                Some("joy_button") => {
                    if o.get("device").and_then(|d| d.as_u64()).unwrap_or(1) == 1 {
                        if let Some(b) = o.get("button").and_then(|b| b.as_u64()) {
                            used_buttons.insert(b);
                        }
                    }
                }
                Some("axis") => {
                    if let Some(a) = o.get("axis").and_then(|a| a.as_str()) {
                        used_axes.insert(a.to_string());
                    }
                }
                Some("hat") => hat_used = true,
                _ => {}
            }
        }
    }
    // buttons for actions outside the plan: spares, then any free one the
    // plan does not reserve (from `first`), then above the Linux 56
    let reserved: HashSet<u64> = crate::buttons::reserved_buttons().collect();
    let order: Vec<u64> = crate::buttons::SPARE
        .iter()
        .copied()
        .chain((first.max(1) as u64..=128).filter(|b| !reserved.contains(b)))
        .collect();
    let take_button = |used: &mut HashSet<u64>| -> Result<u64, String> {
        let b = order
            .iter()
            .copied()
            .find(|b| !used.contains(b))
            .ok_or("no free joystick buttons left")?;
        used.insert(b);
        Ok(b)
    };
    let none = |o: Option<&Value>| {
        o.is_none_or(|o| {
            o.get("out")
                .and_then(|x| x.as_str())
                .is_none_or(|x| x == "none")
        })
    };
    let mut changed = Vec::new();
    for p in m["pages"].as_array_mut().into_iter().flatten() {
        for c in p["controls"].as_array_mut().into_iter().flatten() {
            let kind: Option<ControlKind> = c
                .get("kind")
                .and_then(|k| serde_json::from_value(k.clone()).ok());
            let Some(kind) = kind else { continue };
            let id = c["id"].as_str().unwrap_or("?").to_string();
            // the button plan first: an unbound output whose sc action is planned
            let sc: Vec<Value> = c
                .get("sc")
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();
            for b in &sc {
                let (Some(action), dir) = (
                    b.get("action").and_then(|a| a.as_str()),
                    b.get("dir").and_then(|d| d.as_str()),
                ) else {
                    continue;
                };
                let Some(o) = crate::buttons::planned(action) else {
                    continue;
                };
                let slot = match dir {
                    Some(d) => {
                        if !c.get("dirs").is_some_and(|d| d.is_object()) {
                            c["dirs"] = json!({});
                        }
                        &mut c["dirs"][d]
                    }
                    None => &mut c["output"],
                };
                if none(Some(slot)) {
                    if let Some(n) = o.get("button").and_then(|b| b.as_u64()) {
                        used_buttons.insert(n);
                    }
                    if o.get("out").and_then(|x| x.as_str()) == Some("hat") {
                        hat_used = true;
                    }
                    *slot = o.clone();
                    changed.push(format!(
                        "{id}{}={} (plan)",
                        dir.map(|d| format!(".{d}")).unwrap_or_default(),
                        crate::buttons::key(&o).unwrap_or_default()
                    ));
                }
            }
            match kind {
                ControlKind::Slider | ControlKind::Knob => {
                    if none(c.get("output")) {
                        // the standard axis plan first, then spares, then anything free
                        let axis = crate::axes::planned_for(c)
                            .filter(|a| !used_axes.contains(*a))
                            .or_else(|| {
                                crate::axes::fallback_order().find(|a| !used_axes.contains(*a))
                            })
                            .map(str::to_string)
                            .ok_or("no free axes left (8 per device)")?;
                        used_axes.insert(axis.clone());
                        c["output"] = json!({"out":"axis","axis":axis});
                        changed.push(format!("{id}=axis {axis}"));
                    }
                }
                ControlKind::Dpad
                | ControlKind::Stepper
                | ControlKind::Triangle
                | ControlKind::Xypad => {
                    if kind == ControlKind::Xypad && none(c.get("output")) {
                        let b = take_button(&mut used_buttons)?;
                        c["output"] = json!({"out":"joy_button","button":b});
                        changed.push(format!("{id}=button {b} (reset)"));
                    }
                    let dirs: &[&str] = if kind == ControlKind::Stepper {
                        &["down", "up"]
                    } else if kind == ControlKind::Triangle {
                        &["left", "right", "down", "up"]
                    } else {
                        &["up", "down", "left", "right"]
                    };
                    let empty = c
                        .get("dirs")
                        .is_none_or(|d| d.as_object().is_none_or(|o| o.is_empty()));
                    if kind == ControlKind::Dpad && empty && !hat_used {
                        hat_used = true;
                        c["dirs"] = json!({"up":{"out":"hat","dir":"up"},"down":{"out":"hat","dir":"down"},
                            "left":{"out":"hat","dir":"left"},"right":{"out":"hat","dir":"right"}});
                        changed.push(format!("{id}=hat 1"));
                        continue;
                    }
                    if !c.get("dirs").is_some_and(|d| d.is_object()) {
                        c["dirs"] = json!({});
                    }
                    for d in dirs {
                        if none(c["dirs"].get(*d)) {
                            let b = take_button(&mut used_buttons)?;
                            c["dirs"][*d] = json!({"out":"joy_button","button":b});
                            changed.push(format!("{id}.{d}=button {b}"));
                        }
                    }
                }
                k if k.is_interactive()
                    && none(c.get("output"))
                    && !(k == ControlKind::Custom
                        && c.get("dirs").is_some_and(|d| d.is_object())) =>
                {
                    let b = take_button(&mut used_buttons)?;
                    c["output"] = json!({"out":"joy_button","button":b});
                    changed.push(format!("{id}=button {b}"));
                }
                _ => {}
            }
        }
    }
    Ok(if changed.is_empty() {
        "auto_assign: nothing unbound".into()
    } else {
        format!("auto_assign: {}", changed.join(", "))
    })
}

/// Parse and validate a JSON module.
pub fn finish(v: &Value) -> Result<Module, String> {
    Module::from_json(&v.to_string()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Value {
        let mut v = json!({"name":"Test Deck","pages":[{"name":"Flight","controls":[]}]});
        normalize_module(&mut v);
        v
    }

    #[test]
    fn build_from_scratch() {
        let mut m = base();
        for op in [
            json!({"op":"add_control","page":"flight","control":{"kind":"toggle","label":"Gear","rect":{"x":0,"y":0,"w":140,"h":96}}}),
            json!({"op":"add_control","page":"FLI","control":{"kind":"toggle","label":"Gear","rect":{"x":150,"y":0,"w":140,"h":96}}}),
            json!({"op":"add_control","page":"0","control":{"kind":"slider","label":"Thr","rect":{"x":300,"y":0,"w":80,"h":400}}}),
            json!({"op":"add_control","page":"flight","control":{"kind":"dpad","label":"Shd","rect":{"x":400,"y":0,"w":200,"h":200}}}),
            json!({"op":"add_control","page":"flight","control":{"kind":"toggle","label":"Lights","rect":{"x":0,"y":200,"w":140,"h":96},
                "sc":[{"map":"lights_controller","action":"v_lights"}]}}),
            json!({"op":"auto_assign"}),
        ] {
            apply(&mut m, &op).unwrap();
        }
        let module = finish(&m).unwrap();
        assert_eq!(module.id, "test-deck");
        assert_eq!(module.pages[0].short, "FLI");
        assert!(module.control("gear-2").is_some());
        assert_eq!(
            module.control("gear").unwrap().output.short_label(),
            "JOY 05"
        );
        // past the spare, skip what the button plan reserves
        assert_eq!(
            module.control("gear-2").unwrap().output.short_label(),
            "JOY 57"
        );
        assert_eq!(
            module.control("lights").unwrap().output.short_label(),
            "JOY 34"
        );
        assert!(module.control("thr").unwrap().output.is_analog());
    }

    #[test]
    fn update_replaces_output_and_merges_rest() {
        let mut m = base();
        apply(&mut m, &json!({"op":"add_control","page":"flight","control":{"id":"b","kind":"button","label":"B","rect":{"x":0,"y":0,"w":100,"h":80},"output":{"out":"joy_button","button":3}}})).unwrap();
        apply(&mut m, &json!({"op":"update_control","id":"b","patch":{"label":"Boost","output":{"out":"keys","keys":["lshift"]}}})).unwrap();
        let module = finish(&m).unwrap();
        let c = module.control("b").unwrap();
        assert_eq!(c.label, "Boost");
        assert_eq!(c.output.short_label(), "KEY SHIFT");
    }

    #[test]
    fn bad_ops_are_reported() {
        let mut m = base();
        assert!(apply(&mut m, &json!({"op":"remove_control","id":"nope"})).is_err());
        assert!(apply(&mut m, &json!({"op":"explode"})).is_err());
        assert!(apply(
            &mut m,
            &json!({"op":"add_control","page":"zzz","control":{}})
        )
        .is_err());
    }
}
