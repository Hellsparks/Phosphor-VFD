//! `.schelm` format 2: the panel description a client renders and the host executes.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::output::{HatDir, Output};

pub const FORMAT: u32 = 2;
pub const MAX_PAGES: usize = 32;
pub const MAX_CONTROLS_PER_PAGE: usize = 256;
pub const MAX_BUTTON: u8 = 128;
pub const MAX_DEVICE: u8 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Canvas {
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
    /// Momentary tap.
    Button,
    /// Latching on/off with a status lamp.
    Toggle,
    /// Down while the finger is down.
    Hold,
    /// Two-position switch, same behaviour as toggle.
    Rocker,
    /// Vertical segmented fader, usually bound to an axis.
    Slider,
    /// Four directional pads.
    Dpad,
    /// Rotary dial bound to an axis. Drag up/down or around to turn.
    Knob,
    /// Minus/plus pair; `dirs.down` is minus, `dirs.up` is plus.
    Stepper,
    /// Three-way split (e.g. the power triangle). Drag a point inside a
    /// triangle; on release the panel taps `dirs.up` (reset) once, then
    /// `dirs.left`, `dirs.right` and `dirs.down` (the corners) to move the
    /// split there. `steps` is how many taps reach a corner from the centre.
    Triangle,
    /// Two-way split on a square (e.g. shield faces). Drag a point; on
    /// release the panel taps `output` (reset) once, then `dirs.up`/`dirs.down`
    /// and `dirs.left`/`dirs.right` toward it, up to `steps` taps per side.
    Xypad,
    /// Decoration only: `shape` is `frame` (outlined panel with a header tab),
    /// `rule` (hairline with ticks) or `hatch` (striped plate). Not pressable.
    Deco,
    /// A runtime component: its look and behaviour come from
    /// `components/<component>.js` (+ `.css`) in the config folder, loaded by
    /// the panel without rebuilding the app. Its `press` messages hold
    /// `output`, `dir` messages hold `dirs`, `axis` messages set an axis output.
    Custom,
    /// Status lamp driven by a game signal (`feedback`). Not pressable.
    Lamp,
    /// Bar and readout driven by a numeric game signal (`feedback`).
    Gauge,
    /// Section header text, not interactive.
    Label,
}

impl ControlKind {
    pub fn is_interactive(self) -> bool {
        !matches!(
            self,
            ControlKind::Label | ControlKind::Lamp | ControlKind::Gauge | ControlKind::Deco
        )
    }
    pub fn is_latching(self) -> bool {
        matches!(self, ControlKind::Toggle | ControlKind::Rocker)
    }
}

/// How a latching control drives a digital output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LatchMode {
    /// Output stays down while the control is on.
    #[default]
    Latch,
    /// One tap per change; for games that bind "toggle X" to a key.
    Pulse,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Dirs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<Output>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down: Option<Output>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Output>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<Output>,
}

impl Dirs {
    pub fn get(&self, dir: HatDir) -> Option<&Output> {
        match dir {
            HatDir::Up => self.up.as_ref(),
            HatDir::Down => self.down.as_ref(),
            HatDir::Left => self.left.as_ref(),
            HatDir::Right => self.right.as_ref(),
        }
    }
    fn iter(&self) -> impl Iterator<Item = &Output> {
        [&self.up, &self.down, &self.left, &self.right]
            .into_iter()
            .flatten()
    }
}

fn default_output() -> Output {
    Output::None
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Control {
    pub id: String,
    pub kind: ControlKind,
    #[serde(default)]
    pub label: String,
    pub rect: Rect,
    #[serde(default = "default_output")]
    pub output: Output,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dirs: Option<Dirs>,
    #[serde(default)]
    pub latch: LatchMode,
    /// Initial value: 0/1 for toggles, 0.0..=1.0 for sliders.
    #[serde(default)]
    pub initial: f32,
    /// Accent hint for skins: "warn" renders amber.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    /// Game state this control shows, e.g. the landing gear for a GEAR toggle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<Feedback>,
    /// Star Citizen actions this control is meant for. Only used to write a
    /// game control profile; the host itself never reads it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sc: Vec<ScBind>,
    /// Triangle and xypad: taps from the centre to a corner or edge (default 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<u8>,
    /// Outline: `hex`, `chevron_left`, `chevron_right` or `tab` for buttons,
    /// holds and toggles; `frame`, `rule` or `hatch` for deco.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    /// Custom only: the component's name (file `components/<name>.js`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// Custom only: free settings passed to the component as `def.props`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub props: Option<serde_json::Value>,
}

/// One Star Citizen action bound to a control's output (or one of its `dirs`).
///
/// ```json
/// {"map":"spaceship_movement","action":"v_toggle_landing_system"}
/// {"map":"spaceship_defensive","action":"v_shield_raise_level_forward","dir":"up"}
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScBind {
    /// Action map, e.g. `spaceship_movement`.
    pub map: String,
    /// Action name, e.g. `v_toggle_landing_system`.
    pub action: String,
    /// For dpads and steppers: which direction's output fires the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<HatDir>,
    /// Optional SC activation mode, e.g. `press`, `hold`, `double_tap`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// Binds a control to a game signal (see `vfd-telemetry` for the names).
///
/// ```json
/// {"signal":"gear","on":["deployed"],"busy":["deploying","retracting"]}
/// {"signal":"fuel","max":1.0,"unit":"%"}
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feedback {
    pub signal: String,
    /// Text values that count as "on". Empty: true, non-zero and any text
    /// other than off/none/retracted count as on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on: Vec<String>,
    /// Text values that make the lamp blink (something is moving).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub busy: Vec<String>,
    /// Text values shown as a warning (amber).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warn: Vec<String>,
    /// Gauges: value that fills the bar. Defaults to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    /// Gauges: unit after the number; "%" shows value/max as percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhoneLayout {
    pub canvas: Canvas,
    /// Control id to rect. Controls missing here are hidden on phones.
    pub rects: HashMap<String, Rect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub name: String,
    /// Soft-key label, 2–4 characters (FLT, CBT, PWR).
    pub short: String,
    pub canvas: Canvas,
    pub controls: Vec<Control>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<PhoneLayout>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub format: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<String>,
    pub pages: Vec<Page>,
    /// Runtime components this module uses, carried along in exported files.
    /// The library stores them in its components folder and keeps the module
    /// itself without them.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub components: std::collections::BTreeMap<String, ComponentSource>,
}

/// The source of a runtime component (see `ControlKind::Custom`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentSource {
    pub js: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub css: String,
}

/// Largest component source file.
pub const MAX_COMPONENT_BYTES: usize = 256 * 1024;

/// A component shared on its own: `<name>.vfdc.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentBundle {
    /// Always "phosphor-component"; tells a component file from a module.
    pub kind: String,
    pub format: u32,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub js: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub css: String,
}

pub const COMPONENT_BUNDLE_KIND: &str = "phosphor-component";

impl ComponentBundle {
    pub fn check(&self) -> Result<(), ModuleError> {
        if self.kind != COMPONENT_BUNDLE_KIND {
            return Err(ModuleError::Invalid("not a component file".into()));
        }
        check_component(&self.name, &self.js, &self.css)
    }
}

fn check_component(name: &str, js: &str, css: &str) -> Result<(), ModuleError> {
    if !is_component_name(name) {
        return Err(ModuleError::Invalid(format!(
            "component name {name:?} must be 1-48 characters of a-z, 0-9, - and _"
        )));
    }
    if js.len() > MAX_COMPONENT_BYTES || css.len() > MAX_COMPONENT_BYTES {
        return Err(ModuleError::Invalid(format!(
            "component {name:?} is over 256 KB"
        )));
    }
    if !js.contains("export default") {
        return Err(ModuleError::Invalid(format!(
            "component {name:?} has no `export default`"
        )));
    }
    Ok(())
}

/// Library listing entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    /// Page soft-key labels.
    pub pages: Vec<String>,
    pub controls: usize,
    pub builtin: bool,
}

impl ModuleInfo {
    pub fn of(m: &Module, builtin: bool) -> Self {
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

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ModuleError {
    #[error("invalid JSON: {0}")]
    Json(String),
    #[error("unsupported format {0}, expected {FORMAT}")]
    Format(u32),
    #[error("{0}")]
    Invalid(String),
}

impl Module {
    /// Parse and validate. Format 1 files are migrated first.
    pub fn from_json(text: &str) -> Result<Module, ModuleError> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| ModuleError::Json(e.to_string()))?;
        let format = value.get("format").and_then(|f| f.as_u64()).unwrap_or(0) as u32;
        let module = match format {
            1 => crate::module::migrate::from_v1(&value)?,
            FORMAT => {
                serde_json::from_value(value).map_err(|e| ModuleError::Json(e.to_string()))?
            }
            other => return Err(ModuleError::Format(other)),
        };
        module.validate()?;
        Ok(module)
    }

    pub fn control(&self, id: &str) -> Option<&Control> {
        self.pages
            .iter()
            .flat_map(|p| p.controls.iter())
            .find(|c| c.id == id)
    }

    pub fn controls(&self) -> impl Iterator<Item = &Control> {
        self.pages.iter().flat_map(|p| p.controls.iter())
    }

    pub fn validate(&self) -> Result<(), ModuleError> {
        for (name, c) in &self.components {
            check_component(name, &c.js, &c.css)?;
        }
        let bad = |m: String| Err(ModuleError::Invalid(m));
        if self.format != FORMAT {
            return Err(ModuleError::Format(self.format));
        }
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return bad("module needs an id and a name".into());
        }
        if self.pages.is_empty() || self.pages.len() > MAX_PAGES {
            return bad(format!("module needs 1..={MAX_PAGES} pages"));
        }
        let mut ids = HashSet::new();
        let mut page_ids = HashSet::new();
        for page in &self.pages {
            if !page_ids.insert(page.id.as_str()) {
                return bad(format!("duplicate page id {:?}", page.id));
            }
            if page.short.is_empty() || page.short.chars().count() > 4 {
                return bad(format!("page {:?}: short must be 1-4 characters", page.id));
            }
            if page.controls.len() > MAX_CONTROLS_PER_PAGE {
                return bad(format!("page {:?}: too many controls", page.id));
            }
            check_canvas(&page.canvas, &page.id)?;
            for c in &page.controls {
                if c.id.is_empty() || !ids.insert(c.id.as_str()) {
                    return bad(format!("duplicate or empty control id {:?}", c.id));
                }
                check_rect(&c.rect, &page.canvas, &c.id)?;
                check_control(c)?;
            }
            if let Some(phone) = &page.phone {
                check_canvas(&phone.canvas, &page.id)?;
                for (id, r) in &phone.rects {
                    if !page.controls.iter().any(|c| &c.id == id) {
                        return bad(format!("phone layout names unknown control {id:?}"));
                    }
                    check_rect(r, &phone.canvas, id)?;
                }
            }
        }
        Ok(())
    }
}

fn check_canvas(c: &Canvas, page: &str) -> Result<(), ModuleError> {
    if !(100.0..=8000.0).contains(&c.w) || !(100.0..=8000.0).contains(&c.h) {
        return Err(ModuleError::Invalid(format!(
            "page {page:?}: canvas size out of range"
        )));
    }
    Ok(())
}

fn check_rect(r: &Rect, canvas: &Canvas, id: &str) -> Result<(), ModuleError> {
    let ok = r.x >= 0.0
        && r.y >= 0.0
        && r.w > 0.0
        && r.h > 0.0
        && r.x + r.w <= canvas.w + 0.5
        && r.y + r.h <= canvas.h + 0.5;
    if ok {
        Ok(())
    } else {
        Err(ModuleError::Invalid(format!(
            "control {id:?}: rect outside canvas"
        )))
    }
}

fn check_output(o: &Output, id: &str) -> Result<(), ModuleError> {
    let bad = |m: &str| Err(ModuleError::Invalid(format!("control {id:?}: {m}")));
    match o {
        Output::JoyButton { device, button } => {
            if *device == 0 || *device > MAX_DEVICE {
                return bad("device must be 1-16");
            }
            if *button == 0 || *button > MAX_BUTTON {
                return bad("button must be 1-128");
            }
        }
        Output::Axis { device, .. } | Output::Hat { device, .. } => {
            if *device == 0 || *device > MAX_DEVICE {
                return bad("device must be 1-16");
            }
        }
        Output::Keys { keys } if keys.is_empty() => {
            return bad("keys output needs at least one key")
        }
        Output::Macro { steps } if steps.is_empty() || steps.len() > 64 => {
            return bad("macro needs 1-64 steps")
        }
        _ => {}
    }
    Ok(())
}

/// Component names become file names: a-z, 0-9, `-`, `_`, 1-48 characters.
pub fn is_component_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn check_control(c: &Control) -> Result<(), ModuleError> {
    let bad = |m: &str| Err(ModuleError::Invalid(format!("control {:?}: {m}", c.id)));
    check_output(&c.output, &c.id)?;
    for b in &c.sc {
        let ok = |t: &str| {
            !t.is_empty()
                && t.len() <= 96
                && t.chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
        };
        if !ok(&b.map) || !ok(&b.action) {
            return bad("sc map and action must be 1-96 characters of a-z, 0-9, _ and .");
        }
        if let Some(m) = &b.mode {
            if !ok(m) {
                return bad("sc mode must be a plain word such as press or hold");
            }
        }
    }
    if let Some(f) = &c.feedback {
        if f.signal.trim().is_empty() || f.signal.len() > 128 {
            return bad("feedback signal name must be 1-128 characters");
        }
        if f.max.is_some_and(|m| !m.is_finite() || m <= 0.0) {
            return bad("feedback max must be above 0");
        }
    }
    if let Some(shape) = c.shape.as_deref() {
        let ok = match c.kind {
            ControlKind::Deco => true, // checked below
            ControlKind::Button | ControlKind::Hold | ControlKind::Toggle => {
                matches!(shape, "hex" | "chevron_left" | "chevron_right" | "tab")
            }
            _ => false,
        };
        if !ok {
            return bad("shape must be hex, chevron_left, chevron_right or tab, on a button, hold or toggle");
        }
    }
    match c.kind {
        ControlKind::Slider | ControlKind::Knob => {
            if !matches!(c.output, Output::Axis { .. }) {
                return bad("slider and knob output must be an axis");
            }
            if !(0.0..=1.0).contains(&c.initial) {
                return bad("initial must be 0.0-1.0");
            }
        }
        ControlKind::Dpad | ControlKind::Stepper | ControlKind::Triangle => {
            let Some(dirs) = &c.dirs else {
                return bad("dpad, stepper and triangle need dirs");
            };
            if c.kind == ControlKind::Stepper && (dirs.up.is_none() || dirs.down.is_none()) {
                return bad("stepper needs dirs.up (plus) and dirs.down (minus)");
            }
            if c.kind == ControlKind::Triangle
                && (dirs.left.is_none() || dirs.right.is_none() || dirs.down.is_none())
            {
                return bad(
                    "triangle needs dirs.left, dirs.right and dirs.down (the corners); dirs.up is reset",
                );
            }
            if c.steps.is_some_and(|n| !(1..=20).contains(&n)) {
                return bad("steps must be 1-20");
            }
            for o in dirs.iter() {
                check_output(o, &c.id)?;
                if o.is_analog() {
                    return bad("dpad directions cannot be axes");
                }
            }
        }
        ControlKind::Xypad => {
            let ok = c.dirs.as_ref().is_some_and(|d| {
                d.up.is_some() && d.down.is_some() && d.left.is_some() && d.right.is_some()
            });
            if !ok {
                return bad("xypad needs dirs.up, down, left and right");
            }
            for o in c.dirs.iter().flat_map(|d| d.iter()) {
                check_output(o, &c.id)?;
                if o.is_analog() {
                    return bad("xypad directions cannot be axes");
                }
            }
            if c.output.is_analog() {
                return bad("xypad reset output cannot be an axis");
            }
            if c.steps.is_some_and(|n| !(1..=20).contains(&n)) {
                return bad("steps must be 1-20");
            }
        }
        ControlKind::Custom => {
            let Some(name) = c.component.as_deref() else {
                return bad("custom needs a component name");
            };
            if !is_component_name(name) {
                return bad("component name must be 1-48 characters of a-z, 0-9, - and _");
            }
            for o in c.dirs.iter().flat_map(|d| d.iter()) {
                check_output(o, &c.id)?;
                if o.is_analog() {
                    return bad("custom dirs cannot be axes");
                }
            }
            if c.props
                .as_ref()
                .is_some_and(|p| p.to_string().len() > 16 * 1024)
            {
                return bad("props must be under 16 KB");
            }
        }
        ControlKind::Deco => {
            if !matches!(c.output, Output::None) {
                return bad("deco cannot fire outputs");
            }
            if !matches!(c.shape.as_deref(), None | Some("frame" | "rule" | "hatch")) {
                return bad("deco shape must be frame, rule or hatch");
            }
        }
        ControlKind::Label => {}
        ControlKind::Lamp | ControlKind::Gauge => {
            if c.feedback.is_none() {
                return bad("lamp and gauge need a feedback signal");
            }
            if !matches!(c.output, Output::None) {
                return bad("lamp and gauge cannot fire outputs");
            }
        }
        _ => {
            if c.output.is_analog() {
                return bad("only sliders and knobs can drive an axis");
            }
        }
    }
    Ok(())
}

pub mod migrate {
    //! Format 1 (`Phosphor-VFD` v0.1) to format 2.
    //!
    //! Format 1 bound Star Citizen action names with keyboard fallbacks. Without the
    //! player's keybind export we can only keep the fallback keys, so migrated
    //! controls fire keystrokes. Re-bind them to joystick outputs in the editor.

    use serde_json::Value;

    use super::*;
    use crate::keys::Key;

    fn keys_of(v: Option<&Value>) -> Vec<Key> {
        v.and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|k| k.as_str())
                    .filter_map(Key::parse)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn keys_output(v: Option<&Value>) -> Output {
        let keys = keys_of(v);
        if keys.is_empty() {
            Output::None
        } else {
            Output::Keys { keys }
        }
    }

    fn f(v: &Value, k: &str) -> f32 {
        v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32
    }

    pub fn from_v1(v: &Value) -> Result<Module, ModuleError> {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let canvas_v = v.get("canvas").cloned().unwrap_or(Value::Null);
        let canvas = Canvas {
            w: f(&canvas_v, "width").max(100.0),
            h: f(&canvas_v, "height").max(100.0),
        };
        let mut controls = Vec::new();
        for item in v
            .get("items")
            .and_then(|i| i.as_array())
            .into_iter()
            .flatten()
        {
            let id = item
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let r = item.get("rect").cloned().unwrap_or(Value::Null);
            let rect = Rect {
                x: f(&r, "x"),
                y: f(&r, "y"),
                w: f(&r, "w"),
                h: f(&r, "h"),
            };
            let label = item
                .get("label")
                .or_else(|| item.get("text"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let b = item.get("binding");
            let fallback = b.and_then(|b| b.get("fallbackKeys"));
            let activation = b.and_then(|b| b.get("activation")).and_then(|a| a.as_str());
            let (kind, output, dirs) = match item.get("type").and_then(|t| t.as_str()) {
                Some("toggle") => (ControlKind::Toggle, keys_output(fallback), None),
                Some("rocker") => (ControlKind::Rocker, keys_output(fallback), None),
                Some("hold") => (ControlKind::Hold, keys_output(fallback), None),
                Some("button") if activation == Some("hold") => {
                    (ControlKind::Hold, keys_output(fallback), None)
                }
                Some("button") | Some("stepper") | Some("knob") => {
                    (ControlKind::Button, keys_output(fallback), None)
                }
                Some("slider") => (
                    ControlKind::Slider,
                    Output::Axis {
                        device: 1,
                        axis: crate::output::Axis::Slider,
                        invert: false,
                    },
                    None,
                ),
                Some("dpad") => {
                    let d = b.and_then(|b| b.get("dirs"));
                    let dir = |name: &str| {
                        let o = keys_output(
                            d.and_then(|d| d.get(name))
                                .and_then(|x| x.get("fallbackKeys")),
                        );
                        (o != Output::None).then_some(o)
                    };
                    let dirs = Dirs {
                        up: dir("up"),
                        down: dir("down"),
                        left: dir("left"),
                        right: dir("right"),
                    };
                    (ControlKind::Dpad, Output::None, Some(dirs))
                }
                Some("label") => (ControlKind::Label, Output::None, None),
                _ => continue, // images and unknown types are dropped
            };
            controls.push(Control {
                steps: None,
                shape: None,
                component: None,
                props: None,
                id,
                kind,
                label,
                rect,
                output,
                dirs,
                latch: if kind.is_latching() {
                    LatchMode::Pulse
                } else {
                    LatchMode::Latch
                },
                initial: 0.0,
                accent: None,
                feedback: None,
                sc: Vec::new(),
            });
        }
        Ok(Module {
            format: FORMAT,
            id: s("id"),
            name: s("name"),
            author: s("author"),
            version: s("version"),
            skin: None,
            pages: vec![Page {
                id: "main".into(),
                name: "Main".into(),
                short: "MAIN".into(),
                canvas,
                controls,
                phone: None,
            }],
            components: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../modules/flight-deck.json");

    #[test]
    fn bundled_module_is_valid() {
        let m = Module::from_json(SAMPLE).unwrap();
        assert!(m.pages.len() >= 2);
        assert!(m.control("thr").unwrap().output.is_analog());
    }

    #[test]
    fn rejects_axis_on_button() {
        let mut m = Module::from_json(SAMPLE).unwrap();
        let c = m.pages[0]
            .controls
            .iter_mut()
            .find(|c| c.kind == ControlKind::Toggle)
            .unwrap();
        c.output = Output::Axis {
            device: 1,
            axis: crate::Axis::X,
            invert: false,
        };
        assert!(matches!(m.validate(), Err(ModuleError::Invalid(_))));
    }

    #[test]
    fn triangle_needs_three_corners() {
        let json = |dirs: &str, steps: &str| {
            format!(
                r#"{{"format":2,"id":"t","name":"T","author":"a","version":"1","pages":[{{"id":"p","name":"P","short":"P",
                "canvas":{{"w":400,"h":400}},"controls":[{{"id":"pwr","kind":"triangle","label":"Power",
                "rect":{{"x":0,"y":0,"w":300,"h":280}},{steps}"dirs":{dirs}}}]}}]}}"#
            )
        };
        let full = r#"{"left":{"out":"joy_button","button":1},"right":{"out":"joy_button","button":2},
            "down":{"out":"joy_button","button":3},"up":{"out":"joy_button","button":4}}"#;
        let m = Module::from_json(&json(full, r#""steps":6,"#)).unwrap();
        assert_eq!(m.control("pwr").unwrap().steps, Some(6));
        let no_down =
            r#"{"left":{"out":"joy_button","button":1},"right":{"out":"joy_button","button":2}}"#;
        assert!(Module::from_json(&json(no_down, "")).is_err());
        assert!(Module::from_json(&json(full, r#""steps":0,"#)).is_err());
    }

    #[test]
    fn rejects_duplicate_ids() {
        let mut m = Module::from_json(SAMPLE).unwrap();
        let first = m.pages[0].controls[0].id.clone();
        m.pages[0].controls[1].id = first;
        assert!(m.validate().is_err());
    }

    #[test]
    fn migrates_format_1() {
        let v1 = r#"{"format":1,"id":"x","name":"Old","author":"a","version":"1",
          "canvas":{"width":1024,"height":600},
          "items":[
            {"id":"g","type":"toggle","label":"Gear","rect":{"x":10,"y":10,"w":100,"h":80},
             "binding":{"scAction":"v_toggle_landing_system","fallbackKeys":["n"],"activation":"tap"}},
            {"id":"b","type":"hold","label":"Boost","rect":{"x":120,"y":10,"w":100,"h":80},
             "binding":{"fallbackKeys":["shift"],"activation":"hold"}},
            {"id":"img","type":"image","src":"assets/x.png","rect":{"x":0,"y":0,"w":10,"h":10}}
          ]}"#;
        let m = Module::from_json(v1).unwrap();
        assert_eq!(m.format, 2);
        assert_eq!(m.pages[0].controls.len(), 2);
        assert_eq!(m.control("g").unwrap().output.short_label(), "KEY N");
        assert_eq!(m.control("g").unwrap().latch, LatchMode::Pulse);
    }
}
