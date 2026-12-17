//! The standard axis plan: which of the virtual joystick's 8 axes does which
//! panel job, the same in every module.
//!
//! Flight axes (pitch, yaw, roll and the three strafes) are expected on a
//! separate stick or HOTAS, so none of them is planned here. Star Citizen
//! binds per device, so Phosphor's X is not the stick's X. Keeping each job
//! on one axis in every view means a game binding never has to change when
//! the panel switches modules.

/// (axis, job, action map, Star Citizen action). Names from the game's
/// defaultProfile.xml (4.x LIVE, 2026).
pub const PLAN: &[(&str, &str, &str, &str)] = &[
    (
        "x",
        "Speed limiter",
        "spaceship_movement",
        "v_ifcs_speed_limiter_abs",
    ),
    (
        "y",
        "Acceleration limiter",
        "spaceship_movement",
        "v_accel_range_abs",
    ),
    (
        "z",
        "Mining laser power",
        "spaceship_mining",
        "v_mining_throttle",
    ),
    (
        "rx",
        "Salvage beam spacing",
        "spaceship_salvage",
        "v_salvage_beam_spacing_abs",
    ),
    (
        "ry",
        "Weapon convergence",
        "spaceship_weapons",
        "v_weapon_convergence_distance_abs",
    ),
    (
        "rz",
        "Camera zoom",
        "spaceship_view",
        "v_view_dynamic_zoom_abs",
    ),
];

/// Axes left free for anything else, picked first for controls with no planned job.
pub const SPARE: &[&str] = &["slider", "dial"];

/// The planned axis for a Star Citizen action, if it has one.
pub fn planned(action: &str) -> Option<&'static str> {
    PLAN.iter().find(|p| p.3 == action).map(|p| p.0)
}

/// The planned axis for a control (JSON), from its first `sc` action.
pub fn planned_for(control: &serde_json::Value) -> Option<&'static str> {
    control
        .get("sc")?
        .as_array()?
        .iter()
        .filter_map(|b| b.get("action")?.as_str())
        .find_map(planned)
}

/// Order to try axes for a control with no planned job: spares, then the
/// planned axes (only when the spares are gone).
pub fn fallback_order() -> impl Iterator<Item = &'static str> {
    SPARE.iter().copied().chain(PLAN.iter().map(|p| p.0))
}

/// The plan as a markdown table, for the guide.
pub fn table() -> String {
    let mut s = String::from("| axis | job | Star Citizen action (map) |\n|---|---|---|\n");
    for (axis, job, map, action) in PLAN {
        s.push_str(&format!("| `{axis}` | {job} | `{action}` ({map}) |\n"));
    }
    for axis in SPARE {
        s.push_str(&format!("| `{axis}` | spare | anything else |\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_covers_all_axes_once() {
        let mut all: Vec<&str> = PLAN
            .iter()
            .map(|p| p.0)
            .chain(SPARE.iter().copied())
            .collect();
        all.sort();
        let mut want: Vec<String> = vfd_core::Axis::ALL
            .iter()
            .map(|a| format!("{a:?}").to_lowercase())
            .collect();
        want.sort();
        assert_eq!(all, want);
        assert_eq!(planned("v_mining_throttle"), Some("z"));
    }

    #[test]
    fn guide_has_the_plan() {
        assert!(
            crate::tools::GUIDE.replace("\r\n", "\n").contains(&table()),
            "update the axis table in guide.md"
        );
    }
}
