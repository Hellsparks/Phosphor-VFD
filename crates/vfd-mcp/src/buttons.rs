//! The standard button plan: one output per Star Citizen action, the same in
//! every module, so a game binding never changes when the panel switches
//! modules and two modules never fight over a button.
//!
//! Budget: the Linux virtual joystick has 56 buttons and 2 hats. Everyday
//! actions get buttons (shared ones such as lights or doors once for all
//! modules), each head's nudges on salvage get a hat, and rare actions get
//! right-ctrl + numpad keys, which Star Citizen leaves unbound by default.
//! Button 5 is spare. Names from the game's defaultProfile.xml (4.x LIVE, 2026).

use serde_json::{json, Value};

/// (slot, group, action map, action). Slot: `b<n>` joystick button,
/// `h<n>:<dir>` hat direction, `k:<key>+<key>` key combo.
pub const PLAN: &[(&str, &str, &str, &str)] = &[
    // flight and view, every module
    (
        "b1",
        "Flight",
        "spaceship_movement",
        "v_ifcs_vector_decoupling_toggle",
    ),
    (
        "b2",
        "Flight",
        "spaceship_movement",
        "v_ifcs_toggle_gforce_safety",
    ),
    (
        "b3",
        "Flight",
        "spaceship_movement",
        "v_ifcs_speed_limiter_toggle",
    ),
    ("b6", "Flight", "spaceship_movement", "v_ifcs_toggle_esp"),
    ("b7", "Flight", "spaceship_view", "v_view_freelook_mode"),
    // power
    (
        "b8",
        "Power",
        "spaceship_power",
        "v_engineering_assignment_weapons_increase",
    ),
    (
        "b9",
        "Power",
        "spaceship_power",
        "v_engineering_assignment_shields_increase",
    ),
    (
        "b10",
        "Power",
        "spaceship_power",
        "v_engineering_assignment_engine_increase",
    ),
    ("b11", "Power", "spaceship_power", "v_power_throttle_down"),
    ("b12", "Power", "spaceship_power", "v_power_throttle_up"),
    (
        "b13",
        "Power",
        "spaceship_power",
        "v_engineering_assignment_reset",
    ),
    ("b30", "Power", "spaceship_power", "v_power_toggle"),
    ("b31", "Power", "spaceship_power", "v_power_toggle_shields"),
    (
        "b32",
        "Power",
        "spaceship_power",
        "v_power_toggle_thrusters",
    ),
    ("b33", "Power", "spaceship_power", "v_power_toggle_weapons"),
    // combat
    (
        "b4",
        "Combat",
        "spaceship_weapons",
        "v_weapon_gimbals_state_toggle",
    ),
    (
        "b14",
        "Targeting",
        "spaceship_targeting",
        "v_target_pin_selected",
    ),
    (
        "b15",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_pinned_back",
    ),
    (
        "b16",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_pinned_fwd",
    ),
    (
        "b17",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_hostile_back",
    ),
    (
        "b18",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_under_reticle",
    ),
    (
        "b19",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_hostile_reset",
    ),
    (
        "b20",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_hostile_fwd",
    ),
    (
        "b21",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_back",
    ),
    (
        "b22",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_fwd",
    ),
    (
        "b23",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_reset",
    ),
    (
        "b24",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_friendly_back",
    ),
    (
        "b25",
        "Targeting",
        "spaceship_targeting_advanced",
        "v_target_cycle_friendly_fwd",
    ),
    (
        "b26",
        "Shields",
        "spaceship_defensive",
        "v_shield_reset_level",
    ),
    (
        "b37",
        "Shields",
        "spaceship_defensive",
        "v_shield_raise_level_forward",
    ),
    (
        "b38",
        "Shields",
        "spaceship_defensive",
        "v_shield_raise_level_back",
    ),
    (
        "b39",
        "Shields",
        "spaceship_defensive",
        "v_shield_raise_level_left",
    ),
    (
        "b40",
        "Shields",
        "spaceship_defensive",
        "v_shield_raise_level_right",
    ),
    // ship, every module
    ("b27", "Ship", "spaceship_general", "v_lock_all_doors"),
    ("b28", "Ship", "spaceship_general", "v_unlock_all_doors"),
    ("b29", "Ship", "seat_general", "v_toggle_scan_mode"),
    ("b34", "Ship", "lights_controller", "v_lights"),
    ("b35", "Ship", "spaceship_general", "v_open_all_doors"),
    ("b36", "Ship", "spaceship_general", "v_close_all_doors"),
    // mining
    ("b41", "Mining", "seat_general", "v_toggle_mining_mode"),
    (
        "b42",
        "Mining",
        "spaceship_mining",
        "v_toggle_mining_laser_fire",
    ),
    (
        "b43",
        "Mining",
        "spaceship_mining",
        "v_toggle_mining_laser_type",
    ),
    (
        "b44",
        "Mining",
        "spaceship_mining",
        "v_mining_use_consumable1",
    ),
    (
        "b45",
        "Mining",
        "spaceship_mining",
        "v_mining_use_consumable2",
    ),
    (
        "b46",
        "Mining",
        "spaceship_mining",
        "v_mining_use_consumable3",
    ),
    (
        "b47",
        "Mining",
        "spaceship_mining",
        "v_jettison_volatile_cargo",
    ),
    (
        "b48",
        "Mining",
        "spaceship_mining",
        "v_mining_use_permanent_modifier",
    ),
    // salvage
    ("b49", "Salvage", "seat_general", "v_toggle_salvage_mode"),
    (
        "b50",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_fire_focused",
    ),
    (
        "b51",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_fire_left",
    ),
    (
        "b52",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_fire_right",
    ),
    (
        "b53",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_fire_fracture",
    ),
    (
        "b54",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_fire_disintegrate",
    ),
    (
        "b55",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_gimbal_mode",
    ),
    (
        "b56",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_reset_gimbal",
    ),
    (
        "h1:up",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_up__left",
    ),
    (
        "h1:down",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_down__left",
    ),
    (
        "h1:left",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_left__left",
    ),
    (
        "h1:right",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_right__left",
    ),
    (
        "h2:up",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_up__right",
    ),
    (
        "h2:down",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_down__right",
    ),
    (
        "h2:left",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_left__right",
    ),
    (
        "h2:right",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_nudge_right__right",
    ),
    // rare actions: right ctrl + numpad
    (
        "k:rctrl+np1",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_focus_all_heads",
    ),
    (
        "k:rctrl+np2",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_focus_left",
    ),
    (
        "k:rctrl+np3",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_focus_right",
    ),
    (
        "k:rctrl+np4",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_focus_fracture",
    ),
    (
        "k:rctrl+np5",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_focus_disintegrate",
    ),
    (
        "k:rctrl+np6",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_cycle_modifiers_left",
    ),
    (
        "k:rctrl+np7",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_cycle_modifiers_right",
    ),
    (
        "k:rctrl+np8",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_cycle_modifiers_focused",
    ),
    (
        "k:rctrl+np9",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_cycle_modifiers_structural",
    ),
    (
        "k:rctrl+np0",
        "Salvage",
        "spaceship_salvage",
        "v_salvage_toggle_beam_spacing_axis",
    ),
    (
        "k:rctrl+npplus",
        "Scanning",
        "spaceship_scanning",
        "v_inc_scan_focus_level",
    ),
    (
        "k:rctrl+npminus",
        "Scanning",
        "spaceship_scanning",
        "v_dec_scan_focus_level",
    ),
    (
        "k:rctrl+npmul",
        "Scanning",
        "spaceship_scanning",
        "v_ui_next_scan_tab",
    ),
    (
        "k:rctrl+npdiv",
        "Scanning",
        "spaceship_scanning",
        "v_ui_prev_scan_tab",
    ),
    (
        "k:rctrl+npdot",
        "Scanning",
        "spaceship_scanning",
        "v_ui_next_contact",
    ),
    (
        "k:rctrl+npenter",
        "Scanning",
        "spaceship_scanning",
        "v_ui_prev_contact",
    ),
    (
        "k:rctrl+home",
        "Scanning",
        "spaceship_scanning",
        "v_scanning_trigger_scan",
    ),
];

/// Buttons the plan leaves free for anything else.
pub const SPARE: &[u64] = &[5];

/// Buttons the Linux virtual joystick has.
pub const BUTTONS: u64 = 56;

/// A plan slot as an output JSON object.
pub fn output(slot: &str) -> Value {
    if let Some(b) = slot.strip_prefix('b') {
        json!({"out":"joy_button","device":1,"button":b.parse::<u64>().expect("plan")})
    } else if let Some(h) = slot.strip_prefix('h') {
        let (n, d) = h.split_once(':').expect("plan");
        json!({"out":"hat","device":1,"hat":n.parse::<u64>().expect("plan"),"dir":d})
    } else {
        let keys: Vec<&str> = slot.trim_start_matches("k:").split('+').collect();
        json!({"out":"keys","keys":keys})
    }
}

/// The planned output for a Star Citizen action.
pub fn planned(action: &str) -> Option<Value> {
    PLAN.iter().find(|p| p.3 == action).map(|p| output(p.0))
}

/// Buttons the plan reserves (never handed out for other jobs).
pub fn reserved_buttons() -> impl Iterator<Item = u64> {
    PLAN.iter()
        .filter_map(|p| p.0.strip_prefix('b')?.parse().ok())
}

/// A comparable form of an output: device defaults filled, keys lower case.
pub fn key(o: &Value) -> Option<String> {
    let dev = o.get("device").and_then(|d| d.as_u64()).unwrap_or(1);
    match o.get("out")?.as_str()? {
        "joy_button" => {
            let b = o.get("button")?.as_u64()?;
            Some(if dev == 1 {
                format!("button {b}")
            } else {
                format!("J{dev} button {b}")
            })
        }
        "hat" => Some(format!(
            "hat {} {}",
            o.get("hat").and_then(|h| h.as_u64()).unwrap_or(1),
            o.get("dir")?.as_str()?
        )),
        "keys" => Some(format!(
            "keys {}",
            o.get("keys")?
                .as_array()?
                .iter()
                .filter_map(|k| k.as_str())
                .map(|k| k.to_lowercase())
                .collect::<Vec<_>>()
                .join("+")
        )),
        _ => None,
    }
}

/// Every (output, action) pair of a control (JSON), matching `sc[].dir` to
/// the output that fires it.
pub fn bindings(c: &Value) -> Vec<(Value, String)> {
    let mut out = Vec::new();
    for b in c.get("sc").and_then(|s| s.as_array()).into_iter().flatten() {
        let Some(action) = b.get("action").and_then(|a| a.as_str()) else {
            continue;
        };
        let o = match b.get("dir").and_then(|d| d.as_str()) {
            Some(d) => c.get("dirs").and_then(|ds| ds.get(d)),
            None => c.get("output"),
        };
        if let Some(o) = o {
            out.push((o.clone(), action.to_string()));
        }
    }
    out
}

/// The plan as a markdown table, for the guide.
pub fn table() -> String {
    let mut s = String::from("| output | group | Star Citizen action (map) |\n|---|---|---|\n");
    for (slot, group, map, action) in PLAN {
        let shown = if let Some(b) = slot.strip_prefix('b') {
            format!("button {b}")
        } else if let Some(h) = slot.strip_prefix('h') {
            format!("hat {}", h.replace(':', " "))
        } else {
            slot.trim_start_matches("k:").to_string()
        };
        s.push_str(&format!("| {shown} | {group} | `{action}` ({map}) |\n"));
    }
    for b in SPARE {
        s.push_str(&format!("| button {b} | spare | anything else |\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_is_one_to_one_and_fits() {
        let mut slots: Vec<&str> = PLAN.iter().map(|p| p.0).collect();
        let mut actions: Vec<&str> = PLAN.iter().map(|p| p.3).collect();
        slots.sort();
        actions.sort();
        let n = slots.len();
        slots.dedup();
        actions.dedup();
        assert_eq!(slots.len(), n, "a slot is planned twice");
        assert_eq!(actions.len(), n, "an action is planned twice");
        let mut buttons: Vec<u64> = reserved_buttons().chain(SPARE.iter().copied()).collect();
        buttons.sort();
        assert_eq!(buttons, (1..=BUTTONS).collect::<Vec<_>>());
        for (slot, ..) in PLAN {
            let o = output(slot);
            let m = format!(
                r#"{{"format":2,"id":"t","name":"t","pages":[{{"id":"p","name":"p","short":"P","canvas":{{"w":400,"h":400}},"controls":[{{"id":"c","kind":"button","label":"c","rect":{{"x":0,"y":0,"w":100,"h":100}},"output":{o}}}]}}]}}"#
            );
            vfd_core::Module::from_json(&m).unwrap_or_else(|e| panic!("{slot}: {e}"));
        }
    }

    #[test]
    fn guide_has_the_plan() {
        assert!(
            crate::tools::GUIDE.replace("\r\n", "\n").contains(&table()),
            "update the button table in guide.md"
        );
    }
}
