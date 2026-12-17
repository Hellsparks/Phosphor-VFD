//! Built-in reference for making or changing control kinds (components).
//! The sources are embedded so the reference works without a repository checkout;
//! changing a component means editing these files in the repository and rebuilding.

pub const SKILL: &str = include_str!("../../../skills/phosphor-panels/SKILL.md");

/// (path in the repository, contents)
pub static SOURCES: &[(&str, &str)] = &[
    (
        "panel/src/controls/button.ts",
        include_str!("../../../panel/src/controls/button.ts"),
    ),
    (
        "panel/src/controls/common.ts",
        include_str!("../../../panel/src/controls/common.ts"),
    ),
    (
        "panel/src/controls/controls.css",
        include_str!("../../../panel/src/controls/controls.css"),
    ),
    (
        "panel/src/controls/dpad.ts",
        include_str!("../../../panel/src/controls/dpad.ts"),
    ),
    (
        "panel/src/controls/feedback.ts",
        include_str!("../../../panel/src/controls/feedback.ts"),
    ),
    (
        "panel/src/controls/gauge.css",
        include_str!("../../../panel/src/controls/gauge.css"),
    ),
    (
        "panel/src/controls/gauge.ts",
        include_str!("../../../panel/src/controls/gauge.ts"),
    ),
    (
        "panel/src/controls/index.ts",
        include_str!("../../../panel/src/controls/index.ts"),
    ),
    (
        "panel/src/controls/knob.css",
        include_str!("../../../panel/src/controls/knob.css"),
    ),
    (
        "panel/src/controls/knob.ts",
        include_str!("../../../panel/src/controls/knob.ts"),
    ),
    (
        "panel/src/controls/label.ts",
        include_str!("../../../panel/src/controls/label.ts"),
    ),
    (
        "panel/src/controls/lamp.css",
        include_str!("../../../panel/src/controls/lamp.css"),
    ),
    (
        "panel/src/controls/lamp.ts",
        include_str!("../../../panel/src/controls/lamp.ts"),
    ),
    (
        "panel/src/controls/slider.ts",
        include_str!("../../../panel/src/controls/slider.ts"),
    ),
    (
        "panel/src/controls/stepper.css",
        include_str!("../../../panel/src/controls/stepper.css"),
    ),
    (
        "panel/src/controls/triangle.ts",
        include_str!("../../../panel/src/controls/triangle.ts"),
    ),
    (
        "panel/src/controls/xypad.ts",
        include_str!("../../../panel/src/controls/xypad.ts"),
    ),
    (
        "panel/src/controls/deco.ts",
        include_str!("../../../panel/src/controls/deco.ts"),
    ),
    (
        "panel/src/controls/shapes.css",
        include_str!("../../../panel/src/controls/shapes.css"),
    ),
    (
        "panel/src/controls/stepper.ts",
        include_str!("../../../panel/src/controls/stepper.ts"),
    ),
    (
        "panel/src/controls/toggle.ts",
        include_str!("../../../panel/src/controls/toggle.ts"),
    ),
    (
        "panel/src/controls/types.ts",
        include_str!("../../../panel/src/controls/types.ts"),
    ),
    (
        "panel/src/types.ts",
        include_str!("../../../panel/src/types.ts"),
    ),
    (
        "panel/src/styles/tokens.css",
        include_str!("../../../panel/src/styles/tokens.css"),
    ),
    (
        "panel/src/styles/skins.css",
        include_str!("../../../panel/src/styles/skins.css"),
    ),
    (
        "panel/src/editor/model.ts",
        include_str!("../../../panel/src/editor/model.ts"),
    ),
];

/// How to write a runtime component (no rebuild).
pub const RUNTIME: &str = include_str!("runtime.md");

pub fn get(path: &str) -> Option<&'static str> {
    let path = path.trim_start_matches("./");
    if path == "runtime" || path == "runtime.md" {
        return Some(RUNTIME);
    }
    SOURCES
        .iter()
        .find(|(p, _)| *p == path || p.rsplit('/').next() == Some(path))
        .map(|(_, s)| *s)
}
