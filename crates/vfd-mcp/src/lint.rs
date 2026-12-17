//! Warnings for modules that are valid but will be awkward to use or bind.

use std::collections::HashMap;

use vfd_core::module::LatchMode;
use vfd_core::{ControlKind, Module, Output, Rect};

/// Buttons above this do not exist on the Linux virtual joystick.
pub const LINUX_BUTTONS: u8 = 56;

fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w - 0.5 && b.x < a.x + a.w - 0.5 && a.y < b.y + b.h - 0.5 && b.y < a.y + a.h - 0.5
}

fn key(o: &Output) -> Option<String> {
    match o {
        Output::JoyButton { device, button } => Some(format!("joystick {device} button {button}")),
        Output::Axis { device, axis, .. } => Some(format!("joystick {device} axis {axis:?}")),
        Output::Hat { device, hat, dir } => Some(format!("joystick {device} hat {hat} {dir:?}")),
        _ => None,
    }
}

pub fn lint(m: &Module) -> Vec<String> {
    let mut w = Vec::new();
    let mut outputs: HashMap<String, Vec<String>> = HashMap::new();
    let mut actions: HashMap<String, Vec<String>> = HashMap::new();
    for p in &m.pages {
        for (i, a) in p.controls.iter().enumerate() {
            for b in &p.controls[i + 1..] {
                // deco sits behind other controls on purpose
                let deco = a.kind == ControlKind::Deco || b.kind == ControlKind::Deco;
                if !deco && overlap(&a.rect, &b.rect) {
                    w.push(format!("{}: {} and {} overlap", p.id, a.id, b.id));
                }
            }
            if a.kind.is_interactive() && (a.rect.w < 60.0 || a.rect.h < 50.0) {
                w.push(format!("{}: touch target under 60x50", a.id));
            }
            if [a.rect.x, a.rect.y, a.rect.w, a.rect.h]
                .iter()
                .any(|v| v.fract().abs() > 0.01)
            {
                w.push(format!(
                    "{}: rect uses fractional pixels (a 10 px grid is best)",
                    a.id
                ));
            }
            let mut outs = vec![&a.output];
            if let Some(d) = &a.dirs {
                outs.extend([&d.up, &d.down, &d.left, &d.right].into_iter().flatten());
            }
            for o in outs {
                if let Some(k) = key(o) {
                    outputs.entry(k).or_default().push(a.id.clone());
                }
                if let Output::JoyButton { device: 1, button } = o {
                    if *button > LINUX_BUTTONS {
                        w.push(format!(
                            "{}: button {button} only exists with vJoy on Windows (Linux has {LINUX_BUTTONS})",
                            a.id
                        ));
                    }
                }
            }
            for s in &a.sc {
                let out = match s.dir {
                    Some(d) => a.dirs.as_ref().and_then(|x| x.get(d)),
                    None => Some(&a.output),
                };
                if out.is_none_or(|o| matches!(o, Output::None | Output::Macro { .. })) {
                    w.push(format!(
                        "{}: SC action {} has no joystick/keys output to bind (try auto_assign)",
                        a.id, s.action
                    ));
                }
                actions
                    .entry(format!("{}/{}", s.map, s.action))
                    .or_default()
                    .push(a.id.clone());
            }
            if a.kind.is_latching()
                && a.latch == LatchMode::Latch
                && a.feedback.is_none()
                && !a.sc.is_empty()
                && !matches!(a.output, Output::None)
            {
                w.push(format!(
                    "{}: latch mode holds the button down while on; Star Citizen toggle actions want \"latch\":\"pulse\" or a feedback signal",
                    a.id
                ));
            }
            if let Ok(cv) = serde_json::to_value(a) {
                for (o, action) in crate::buttons::bindings(&cv) {
                    if let (Some(want), Some(have)) =
                        (crate::buttons::planned(&action), crate::buttons::key(&o))
                    {
                        let want = crate::buttons::key(&want).unwrap_or_default();
                        if want != have {
                            w.push(format!(
                                "{}: {action} is on {want} in the button plan, not {have}",
                                a.id
                            ));
                        }
                    }
                }
            }
            if let Output::Axis { axis, .. } = &a.output {
                let axis = format!("{axis:?}").to_lowercase();
                for b in &a.sc {
                    if let Some(want) = crate::axes::planned(&b.action) {
                        if want != axis {
                            w.push(format!(
                                "{}: {} is on axis {want} in the standard axis plan, not {axis}",
                                a.id, b.action
                            ));
                        }
                    }
                }
            }
            if a.kind.is_interactive()
                && a.kind != ControlKind::Dpad
                && a.kind != ControlKind::Stepper
                && a.kind != ControlKind::Triangle
                && a.kind != ControlKind::Xypad
                && !(a.kind == ControlKind::Custom && a.dirs.is_some())
                && matches!(a.output, Output::None)
            {
                w.push(format!(
                    "{}: interactive control without an output (try auto_assign)",
                    a.id
                ));
            }
        }
    }
    let mut dup: Vec<String> = outputs
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(k, ids)| format!("{k} is used by {}", ids.join(", ")))
        .collect();
    dup.sort();
    w.extend(dup);
    let mut dup: Vec<String> = actions
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(k, ids)| {
            format!(
                "Star Citizen action {k} is on {} (only fine if intended)",
                ids.join(", ")
            )
        })
        .collect();
    dup.sort();
    w.extend(dup);
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_module_lints_and_exports() {
        let m = vfd_server::library::builtin();
        for w in lint(&m) {
            println!("{w}");
        }
        let p = crate::sc::profile(&m, "phosphor", 1);
        assert!(p.bound >= 20, "{}", p.bound);
        assert!(p.xml.contains(r#"<rebind input="js1_button4"/>"#));
        assert!(p.xml.contains(r#"<rebind input="js1_hat1_up"/>"#));
    }
}
