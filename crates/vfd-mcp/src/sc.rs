//! Star Citizen: a catalog of action names and the control profile writer.
//!
//! CIG does not publish the action list. The names here come from exported
//! profiles and from the action list in the game's executable, each tagged
//! with where it was seen. Names change between patches: check the result in
//! game (Options > Keybindings) and correct the `sc` entries if one is off.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde_json::{json, Value};
use vfd_core::{Axis, Module, Output};

/// Where a name was seen.
pub const SOURCES: &[(&str, &str)] = &[
    ("5.0", "action allowlist of the 5.0 PTU telemetry service (github.com/magmahindenburg/StarCitizenTelemetry)"),
    ("2025", "a joystick profile exported in 2025 (gist.github.com/coderberry/dc8eb8f41bc6a0175e564bc3bff072b0)"),
    ("4.x", "defaultProfile.xml of an installed 4.x LIVE build (2026); the most current"),
    ("3.0", "a full 3.0 keyboard export (gist.github.com/an3k/1fe4a6782e1d21e7821f64af208a22b5); oldest, most likely renamed"),
];

pub struct Action {
    pub label: &'static str,
    pub map: &'static str,
    pub action: &'static str,
    /// Suggested control kind.
    pub kind: &'static str,
    /// Suggested feedback signal, if the game reports this state.
    pub signal: &'static str,
    pub seen: &'static str,
}

macro_rules! a {
    ($label:literal, $map:literal, $action:literal, $kind:literal, $signal:literal, $seen:literal) => {
        Action {
            label: $label,
            map: $map,
            action: $action,
            kind: $kind,
            signal: $signal,
            seen: $seen,
        }
    };
}

pub static CATALOG: &[Action] = &[
    // seen in the installed 4.x game (defaultProfile.xml)
    a!(
        "Speed limiter axis",
        "spaceship_movement",
        "v_ifcs_speed_limiter_abs",
        "slider",
        "",
        "4.x"
    ),
    a!(
        "Acceleration limiter axis",
        "spaceship_movement",
        "v_accel_range_abs",
        "slider",
        "",
        "4.x"
    ),
    a!(
        "Mining laser power axis",
        "spaceship_mining",
        "v_mining_throttle",
        "slider",
        "",
        "4.x"
    ),
    a!(
        "Salvage beam spacing axis",
        "spaceship_salvage",
        "v_salvage_beam_spacing_abs",
        "slider",
        "",
        "4.x"
    ),
    a!(
        "Weapon convergence axis",
        "spaceship_weapons",
        "v_weapon_convergence_distance_abs",
        "knob",
        "",
        "4.x"
    ),
    a!(
        "Camera zoom axis",
        "spaceship_view",
        "v_view_dynamic_zoom_abs",
        "slider",
        "",
        "4.x"
    ),
    a!(
        "Speed limiter toggle",
        "spaceship_movement",
        "v_ifcs_speed_limiter_toggle",
        "toggle",
        "ifcs.limiter",
        "4.x"
    ),
    a!(
        "Power triangle: more to weapons",
        "spaceship_power",
        "v_engineering_assignment_weapons_increase",
        "triangle",
        "",
        "4.x"
    ),
    a!(
        "Power triangle: more to shields",
        "spaceship_power",
        "v_engineering_assignment_shields_increase",
        "triangle",
        "",
        "4.x"
    ),
    a!(
        "Power triangle: more to engines",
        "spaceship_power",
        "v_engineering_assignment_engine_increase",
        "triangle",
        "",
        "4.x"
    ),
    a!(
        "Power triangle reset",
        "spaceship_power",
        "v_engineering_assignment_reset",
        "triangle",
        "",
        "4.x"
    ),
    a!(
        "Max power up",
        "spaceship_power",
        "v_power_throttle_up",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Max power down",
        "spaceship_power",
        "v_power_throttle_down",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Gimbal lock toggle",
        "spaceship_weapons",
        "v_weapon_gimbals_state_toggle",
        "toggle",
        "",
        "4.x"
    ),
    a!(
        "Pin selected target",
        "spaceship_targeting",
        "v_target_pin_selected",
        "button",
        "",
        "4.x"
    ),
    a!(
        "Target under reticle",
        "spaceship_targeting_advanced",
        "v_target_under_reticle",
        "button",
        "",
        "4.x"
    ),
    a!(
        "Cycle hostile back",
        "spaceship_targeting_advanced",
        "v_target_cycle_hostile_back",
        "button",
        "",
        "4.x"
    ),
    a!(
        "Target nearest hostile (cycle reset)",
        "spaceship_targeting_advanced",
        "v_target_cycle_hostile_reset",
        "button",
        "",
        "4.x"
    ),
    a!(
        "Cycle friendly forward",
        "spaceship_targeting_advanced",
        "v_target_cycle_friendly_fwd",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Cycle friendly back",
        "spaceship_targeting_advanced",
        "v_target_cycle_friendly_back",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Cycle pinned forward",
        "spaceship_targeting_advanced",
        "v_target_cycle_pinned_fwd",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Cycle pinned back",
        "spaceship_targeting_advanced",
        "v_target_cycle_pinned_back",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Cycle subsystem forward",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_fwd",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Cycle subsystem back",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_back",
        "stepper",
        "",
        "4.x"
    ),
    a!(
        "Subsystem reset",
        "spaceship_targeting_advanced",
        "v_target_cycle_subitem_reset",
        "button",
        "",
        "4.x"
    ),
    a!(
        "Free look",
        "spaceship_view",
        "v_view_freelook_mode",
        "hold",
        "",
        "4.x"
    ),
    // flight systems
    a!(
        "Landing gear toggle",
        "spaceship_movement",
        "v_toggle_landing_system",
        "toggle",
        "gear",
        "5.0 3.0"
    ),
    a!(
        "Landing gear deploy",
        "spaceship_movement",
        "v_deploy_landing_system",
        "button",
        "gear",
        "5.0"
    ),
    a!(
        "Landing gear retract",
        "spaceship_movement",
        "v_retract_landing_system",
        "button",
        "gear",
        "5.0"
    ),
    a!(
        "Autoland",
        "spaceship_movement",
        "v_autoland",
        "hold",
        "",
        "3.0"
    ),
    a!(
        "Request landing / takeoff (ATC)",
        "spaceship_movement",
        "v_atc_request",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Request docking",
        "spaceship_docking",
        "v_toggle_docking_request",
        "button",
        "",
        "5.0"
    ),
    a!(
        "VTOL toggle",
        "spaceship_movement",
        "v_vtol_toggle",
        "toggle",
        "vtol",
        "5.0"
    ),
    a!(
        "VTOL on",
        "spaceship_movement",
        "v_vtol_on",
        "button",
        "vtol",
        "5.0"
    ),
    a!(
        "VTOL off",
        "spaceship_movement",
        "v_vtol_off",
        "button",
        "vtol",
        "5.0"
    ),
    a!(
        "Ship lights",
        "lights_controller",
        "v_lights",
        "toggle",
        "lights",
        "3.0"
    ),
    a!(
        "Flight ready",
        "spaceship_general",
        "v_flightready",
        "button",
        "",
        "5.0 3.0"
    ),
    a!(
        "Transform cycle",
        "spaceship_movement",
        "v_transform_cycle",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Advanced flight HUD toggle",
        "spaceship_movement",
        "v_flight_advanced_hud_toggle",
        "toggle",
        "",
        "5.0"
    ),
    // power
    a!(
        "Power all toggle",
        "spaceship_power",
        "v_power_toggle",
        "toggle",
        "",
        "5.0 3.0"
    ),
    a!(
        "Power on",
        "spaceship_power",
        "v_power_set_on",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Power off",
        "spaceship_power",
        "v_power_set_off",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Thrusters power toggle",
        "spaceship_power",
        "v_power_toggle_thrusters",
        "toggle",
        "power.engines",
        "5.0"
    ),
    a!(
        "Shields power toggle",
        "spaceship_power",
        "v_power_toggle_shields",
        "toggle",
        "power.shield_generators",
        "5.0"
    ),
    a!(
        "Weapons power toggle",
        "spaceship_power",
        "v_power_toggle_weapons",
        "toggle",
        "power.weapons",
        "5.0"
    ),
    // modes
    a!(
        "Master mode cycle (SCM/NAV)",
        "spaceship_movement",
        "v_master_mode_cycle",
        "button",
        "mode",
        "5.0"
    ),
    a!(
        "Master mode NAV",
        "spaceship_movement",
        "v_master_mode_set_nav",
        "button",
        "mode",
        "5.0"
    ),
    a!(
        "Master mode SCM",
        "spaceship_movement",
        "v_master_mode_set_scm",
        "button",
        "mode",
        "5.0"
    ),
    a!(
        "Quantum mode (spool)",
        "seat_general",
        "v_set_quantum_mode",
        "toggle",
        "mode.spooled",
        "5.0"
    ),
    a!(
        "Quantum jump engage",
        "spaceship_quantum",
        "v_toggle_qdrive_engagement",
        "hold",
        "",
        "5.0 3.0"
    ),
    a!(
        "Flight operator mode",
        "seat_general",
        "v_set_flight_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Guns operator mode",
        "seat_general",
        "v_set_guns_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Mining operator mode",
        "seat_general",
        "v_set_mining_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Salvage operator mode",
        "seat_general",
        "v_set_salvage_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Scan operator mode",
        "seat_general",
        "v_set_scan_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Refuel operator mode",
        "seat_general",
        "v_set_refuel_mode",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Operator mode next",
        "seat_general",
        "v_operator_mode_cycle_forward",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Operator mode previous",
        "seat_general",
        "v_operator_mode_cycle_back",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Mining mode toggle (older)",
        "seat_general",
        "v_toggle_mining_mode",
        "toggle",
        "",
        "2025"
    ),
    a!(
        "Scan mode toggle (older)",
        "seat_general",
        "v_toggle_scan_mode",
        "toggle",
        "",
        "2025"
    ),
    a!(
        "Missile mode toggle",
        "seat_general",
        "v_toggle_missile_mode",
        "toggle",
        "",
        "2025"
    ),
    // IFCS
    a!(
        "Decoupled toggle",
        "spaceship_movement",
        "v_ifcs_vector_decoupling_toggle",
        "rocker",
        "ifcs.coupled",
        "5.0"
    ),
    a!(
        "Decoupled toggle (older name)",
        "spaceship_movement",
        "v_ifcs_toggle_vector_decoupling",
        "rocker",
        "ifcs.coupled",
        "2025 3.0"
    ),
    a!(
        "ESP toggle",
        "spaceship_movement",
        "v_ifcs_toggle_esp",
        "toggle",
        "ifcs.esp",
        "5.0 3.0"
    ),
    a!(
        "G-safe toggle",
        "spaceship_movement",
        "v_ifcs_toggle_gforce_safety",
        "toggle",
        "ifcs.gsafe",
        "5.0 3.0"
    ),
    a!(
        "Proximity assist toggle",
        "spaceship_movement",
        "v_ifcs_proximity_assist_toggle",
        "toggle",
        "ifcs.proximity",
        "5.0"
    ),
    a!(
        "Speed limiter toggle",
        "spaceship_movement",
        "v_ifcs_toggle_speed_limiter",
        "toggle",
        "ifcs.limiter",
        "2025"
    ),
    a!(
        "Reset G-meter max",
        "spaceship_movement",
        "v_ifcs_reset_gmeter_max",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Boost / afterburner",
        "spaceship_movement",
        "v_afterburner",
        "hold",
        "boost",
        "2025 3.0"
    ),
    a!(
        "Boost (older)",
        "spaceship_movement",
        "v_boost",
        "hold",
        "boost",
        "3.0"
    ),
    a!(
        "Space brake",
        "spaceship_movement",
        "v_brake",
        "hold",
        "",
        "3.0"
    ),
    a!(
        "Match target velocity",
        "spaceship_movement",
        "v_target_match_vel",
        "button",
        "",
        "3.0"
    ),
    a!(
        "Forward/back thrust axis (throttle)",
        "spaceship_movement",
        "v_strafe_longitudinal",
        "slider",
        "",
        "2025"
    ),
    a!(
        "Strafe lateral axis",
        "spaceship_movement",
        "v_strafe_lateral",
        "slider",
        "",
        "2025"
    ),
    a!(
        "Strafe vertical axis",
        "spaceship_movement",
        "v_strafe_vertical",
        "slider",
        "",
        "2025"
    ),
    // doors, seat, emergencies
    a!(
        "Doors toggle all",
        "spaceship_general",
        "v_toggle_all_doors",
        "toggle",
        "",
        "5.0"
    ),
    a!(
        "Doors open all",
        "spaceship_general",
        "v_open_all_doors",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Doors close all",
        "spaceship_general",
        "v_close_all_doors",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Door locks toggle all",
        "spaceship_general",
        "v_toggle_all_doorlocks",
        "toggle",
        "",
        "5.0"
    ),
    a!(
        "Lock all doors",
        "spaceship_general",
        "v_lock_all_doors",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Unlock all doors",
        "spaceship_general",
        "v_unlock_all_doors",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Port locks toggle all",
        "spaceship_general",
        "v_toggle_all_portlocks",
        "toggle",
        "",
        "5.0"
    ),
    a!(
        "Exit seat",
        "spaceship_general",
        "v_exit",
        "hold",
        "seated",
        "3.0"
    ),
    a!(
        "Emergency exit",
        "seat_general",
        "v_emergency_exit",
        "hold",
        "",
        "5.0"
    ),
    a!("Eject", "seat_general", "v_eject", "hold", "", "5.0"),
    a!(
        "Self destruct",
        "spaceship_general",
        "v_self_destruct",
        "hold",
        "",
        "5.0 3.0"
    ),
    a!(
        "Light amplification toggle",
        "seat_general",
        "v_light_amplification_toggle",
        "toggle",
        "",
        "5.0"
    ),
    // sensors, targets, comms
    a!(
        "Radar ping",
        "spaceship_radar",
        "v_invoke_ping",
        "button",
        "",
        "5.0 2025"
    ),
    a!(
        "Hail target",
        "spaceship_target_hailing",
        "v_target_hail",
        "button",
        "",
        "5.0"
    ),
    a!(
        "Target nearest hostile",
        "spaceship_targeting",
        "v_target_nearest_hostile",
        "button",
        "",
        "3.0"
    ),
    a!(
        "Cycle hostile targets",
        "spaceship_targeting",
        "v_target_cycle_hostile_fwd",
        "button",
        "",
        "3.0"
    ),
    a!(
        "Cycle all targets",
        "spaceship_targeting",
        "v_target_cycle_all_fwd",
        "button",
        "",
        "3.0"
    ),
    a!(
        "Gimbal lock toggle",
        "spaceship_targeting",
        "v_toggle_weapon_gimbal_lock",
        "toggle",
        "",
        "3.0"
    ),
    a!(
        "Starmap",
        "spaceship_hud",
        "v_starmap",
        "button",
        "",
        "2025 3.0"
    ),
    a!(
        "Scoreboard",
        "spaceship_hud",
        "v_hud_open_scoreboard",
        "button",
        "",
        "2025 3.0"
    ),
    // weapons and defense
    a!(
        "Fire weapon group 1",
        "spaceship_weapons",
        "v_attack_group1",
        "hold",
        "",
        "2025"
    ),
    a!(
        "Fire weapon group 2",
        "spaceship_weapons",
        "v_attack_group2",
        "hold",
        "",
        "2025"
    ),
    a!(
        "Cycle aim mode",
        "spaceship_weapons",
        "v_weapon_cycle_aimmode",
        "button",
        "",
        "2025"
    ),
    a!(
        "Launch missile",
        "spaceship_missiles",
        "v_weapon_toggle_launch_missile",
        "hold",
        "",
        "2025"
    ),
    a!(
        "Cycle missile type",
        "spaceship_missiles",
        "v_weapon_cycle_missile_fwd",
        "button",
        "",
        "2025"
    ),
    a!(
        "Launch decoy (flare)",
        "spaceship_defensive",
        "v_weapon_countermeasure_decoy_launch",
        "button",
        "decoy",
        "2025"
    ),
    a!(
        "Launch noise (chaff)",
        "spaceship_defensive",
        "v_weapon_countermeasure_noise_launch",
        "button",
        "noise",
        "2025"
    ),
    a!(
        "Shield raise front",
        "spaceship_defensive",
        "v_shield_raise_level_forward",
        "dpad",
        "shield.0",
        "3.0"
    ),
    a!(
        "Shield raise back",
        "spaceship_defensive",
        "v_shield_raise_level_back",
        "dpad",
        "",
        "3.0"
    ),
    a!(
        "Shield raise left",
        "spaceship_defensive",
        "v_shield_raise_level_left",
        "dpad",
        "",
        "3.0"
    ),
    a!(
        "Shield raise right",
        "spaceship_defensive",
        "v_shield_raise_level_right",
        "dpad",
        "",
        "3.0"
    ),
    a!(
        "Shield reset",
        "spaceship_defensive",
        "v_shield_reset_level",
        "button",
        "",
        "3.0"
    ),
    // industry
    a!(
        "Mining laser fire",
        "spaceship_mining",
        "v_toggle_mining_laser_fire",
        "toggle",
        "",
        "2025"
    ),
    a!(
        "Mining laser type",
        "spaceship_mining",
        "v_toggle_mining_laser_type",
        "button",
        "",
        "2025"
    ),
    a!(
        "Mining power up",
        "spaceship_mining",
        "v_increase_mining_throttle",
        "stepper",
        "",
        "2025"
    ),
    a!(
        "Mining power down",
        "spaceship_mining",
        "v_decrease_mining_throttle",
        "stepper",
        "",
        "2025"
    ),
    a!(
        "Scan trigger",
        "spaceship_scanning",
        "v_scanning_trigger_scan",
        "hold",
        "",
        "2025"
    ),
    a!(
        "Scan focus up",
        "spaceship_scanning",
        "v_inc_scan_focus_level",
        "stepper",
        "",
        "2025"
    ),
    a!(
        "Scan focus down",
        "spaceship_scanning",
        "v_dec_scan_focus_level",
        "stepper",
        "",
        "2025"
    ),
];

/// Catalog entries matching every word of `query` (case-insensitive).
pub fn search(query: &str) -> Vec<Value> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    CATALOG
        .iter()
        .filter(|a| {
            let hay = format!("{} {} {} {}", a.label, a.map, a.action, a.signal).to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .map(|a| {
            json!({"label":a.label,"map":a.map,"action":a.action,"kind":a.kind,
                   "signal":(!a.signal.is_empty()).then_some(a.signal),"seen":a.seen})
        })
        .collect()
}

fn axis_name(a: Axis) -> &'static str {
    match a {
        Axis::X => "x",
        Axis::Y => "y",
        Axis::Z => "z",
        Axis::Rx => "rotx",
        Axis::Ry => "roty",
        Axis::Rz => "rotz",
        Axis::Slider => "slider1",
        Axis::Dial => "slider2",
    }
}

fn kb_name(k: &str) -> String {
    match k {
        "dot" => "period".into(),
        "pageup" => "pgup".into(),
        "pagedown" => "pgdn".into(),
        "npmul" => "np_multiply".into(),
        "npdiv" => "np_divide".into(),
        "npminus" => "np_subtract".into(),
        "npplus" => "np_add".into(),
        "npenter" => "np_enter".into(),
        "npdot" => "np_period".into(),
        n if n.starts_with("np") && n.len() == 3 => format!("np_{}", &n[2..]),
        other => other.into(),
    }
}

/// SC input name for an output, or None when it has no SC equivalent.
pub fn input_name(o: &Output, js_first: u8) -> Option<String> {
    let js = |d: u8| js_first as u32 + d as u32 - 1;
    match o {
        Output::JoyButton { device, button } => Some(format!("js{}_button{button}", js(*device))),
        Output::Axis { device, axis, .. } => {
            Some(format!("js{}_{}", js(*device), axis_name(*axis)))
        }
        Output::Hat { device, hat, dir } => Some(format!(
            "js{}_hat{hat}_{}",
            js(*device),
            format!("{dir:?}").to_lowercase()
        )),
        Output::Keys { keys } => Some(format!(
            "kb1_{}",
            keys.iter()
                .map(|k| kb_name(k.name()))
                .collect::<Vec<_>>()
                .join("+")
        )),
        _ => None,
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// (input, activation mode) pairs of one action.
type Rebinds = Vec<(String, Option<String>)>;

pub struct Profile {
    pub xml: String,
    pub bound: usize,
    pub notes: Vec<String>,
}

/// Write an SC control profile (`layout_*.xml`) for every `sc` entry in the
/// module. `js_first` is the SC joystick number of Phosphor's device 1.
pub fn profile(m: &Module, name: &str, js_first: u8) -> Profile {
    let mut maps: BTreeMap<String, BTreeMap<String, Rebinds>> = BTreeMap::new();
    let mut notes = Vec::new();
    let mut joysticks = std::collections::BTreeSet::new();
    let mut bound = 0;
    for c in m.controls() {
        for b in &c.sc {
            let out = match b.dir {
                Some(d) => c.dirs.as_ref().and_then(|x| x.get(d)),
                None => Some(&c.output),
            };
            let Some(input) = out.and_then(|o| input_name(o, js_first)) else {
                notes.push(format!(
                    "{}: {} skipped (macros and empty outputs cannot be bound in a profile)",
                    c.id, b.action
                ));
                continue;
            };
            if let Some(
                Output::JoyButton { device, .. }
                | Output::Axis { device, .. }
                | Output::Hat { device, .. },
            ) = out
            {
                joysticks.insert(js_first as u32 + *device as u32 - 1);
            }
            maps.entry(b.map.clone())
                .or_default()
                .entry(b.action.clone())
                .or_default()
                .push((input, b.mode.clone()));
            bound += 1;
        }
    }
    let label = esc(name);
    let mut x = String::new();
    let _ = writeln!(
        x,
        r#"<ActionMaps version="1" optionsVersion="2" rebindVersion="2" profileName="{label}">"#
    );
    let _ = writeln!(
        x,
        r#" <CustomisationUIHeader label="{label}" description="Phosphor VFD: {}" image="">"#,
        esc(&m.name)
    );
    let _ = writeln!(x, "  <devices>");
    let _ = writeln!(x, r#"   <keyboard instance="1"/>"#);
    for j in &joysticks {
        let _ = writeln!(x, r#"   <joystick instance="{j}"/>"#);
    }
    let _ = writeln!(x, "  </devices>");
    let _ = writeln!(x, " </CustomisationUIHeader>");
    for j in &joysticks {
        let _ = writeln!(x, r#" <options type="joystick" instance="{j}"/>"#);
    }
    let _ = writeln!(x, " <modifiers />");
    for (map, actions) in &maps {
        let _ = writeln!(x, r#" <actionmap name="{}">"#, esc(map));
        for (action, inputs) in actions {
            let _ = writeln!(x, r#"  <action name="{}">"#, esc(action));
            for (input, mode) in inputs {
                match mode {
                    Some(mode) => {
                        let _ = writeln!(
                            x,
                            r#"   <rebind input="{}" activationMode="{}"/>"#,
                            esc(input),
                            esc(mode)
                        );
                    }
                    None => {
                        let _ = writeln!(x, r#"   <rebind input="{}"/>"#, esc(input));
                    }
                }
            }
            let _ = writeln!(x, "  </action>");
        }
        let _ = writeln!(x, " </actionmap>");
    }
    x.push_str("</ActionMaps>\n");
    if bound == 0 {
        notes.push(
            "no control has an `sc` action yet; add some with edit_module (see sc_actions)".into(),
        );
    }
    Profile {
        xml: x,
        bound,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_buttons_hats_axes_and_keys() {
        let m = Module::from_json(
            r#"{"format":2,"id":"t","name":"T","pages":[{"id":"p","name":"P","short":"P","canvas":{"w":1120,"h":640},"controls":[
            {"id":"gear","kind":"toggle","label":"Gear","rect":{"x":0,"y":0,"w":100,"h":80},"latch":"pulse",
             "output":{"out":"joy_button","button":4},"sc":[{"map":"spaceship_movement","action":"v_toggle_landing_system"}]},
            {"id":"thr","kind":"slider","label":"Thr","rect":{"x":110,"y":0,"w":80,"h":300},
             "output":{"out":"axis","axis":"rz"},"sc":[{"map":"spaceship_movement","action":"v_strafe_longitudinal"}]},
            {"id":"shd","kind":"dpad","label":"Shd","rect":{"x":200,"y":0,"w":200,"h":200},
             "dirs":{"up":{"out":"hat","dir":"up"}},"sc":[{"map":"spaceship_defensive","action":"v_shield_raise_level_forward","dir":"up"}]},
            {"id":"doors","kind":"button","label":"Doors","rect":{"x":410,"y":0,"w":100,"h":80},
             "output":{"out":"keys","keys":["lalt","np8"]},"sc":[{"map":"spaceship_general","action":"v_toggle_all_doors","mode":"press"}]}
            ]}]}"#,
        )
        .unwrap();
        let p = profile(&m, "Phosphor", 2);
        assert_eq!(p.bound, 4);
        assert!(
            p.xml.contains(r#"<rebind input="js2_button4"/>"#),
            "{}",
            p.xml
        );
        assert!(p.xml.contains(r#"<rebind input="js2_rotz"/>"#));
        assert!(p.xml.contains(r#"<rebind input="js2_hat1_up"/>"#));
        assert!(p
            .xml
            .contains(r#"<rebind input="kb1_lalt+np_8" activationMode="press"/>"#));
        assert!(p.xml.contains(r#"<joystick instance="2"/>"#));
    }

    #[test]
    fn search_matches_all_words() {
        assert!(search("landing gear")
            .iter()
            .any(|a| a["action"] == "v_toggle_landing_system"));
        assert!(search("zzzz").is_empty());
    }
}
