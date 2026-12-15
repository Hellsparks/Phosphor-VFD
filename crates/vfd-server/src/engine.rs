//! The engine turns panel events into output calls.
//!
//! It is synchronous and owns the [`OutputSink`]. Anything that must happen
//! later (tap release, macro steps) comes back as an [`Effect::After`] for the
//! async driver to schedule. That keeps all timing logic testable without a clock.
//!
//! Digital outputs are reference counted per owner, so two devices holding the
//! same button only release it when both let go, and a disconnecting device
//! releases everything it held.

use std::collections::HashMap;
use std::time::Duration;

use vfd_core::module::{Control, ControlKind, LatchMode};
use vfd_core::output::MacroStep;
use vfd_core::protocol::{ClientMsg, ServerMsg, Value};
use vfd_core::{HatDir, Key, Module, Output};
use vfd_output::OutputSink;

pub const TAP_MS: u64 = 40;

/// One digital line that is either down or up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Line {
    Joy { device: u8, button: u8 },
    Hat { device: u8, hat: u8, dir: HatDir },
    Key(Key),
}

/// Who holds a line. Connections own holds; latches and timers own themselves.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Owner {
    Conn(u64),
    Latch(String),
    Timer(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Broadcast(ServerMsg),
    /// Release `line` for `owner` after the delay.
    After(Duration, Owner, Vec<Line>, bool),
}

pub struct Engine {
    module: Module,
    out: Box<dyn OutputSink>,
    state: HashMap<String, Value>,
    holds: HashMap<Line, Vec<Owner>>,
    next_timer: u64,
}

fn lines_of(o: &Output) -> Vec<Line> {
    match o {
        Output::JoyButton { device, button } => vec![Line::Joy { device: *device, button: *button }],
        Output::Hat { device, hat, dir } => vec![Line::Hat { device: *device, hat: *hat, dir: *dir }],
        Output::Keys { keys } => keys.iter().copied().map(Line::Key).collect(),
        _ => vec![],
    }
}

impl Engine {
    pub fn new(module: Module, out: Box<dyn OutputSink>) -> Self {
        let mut e = Engine { module, out, state: HashMap::new(), holds: HashMap::new(), next_timer: 1 };
        e.apply_initial_state();
        e
    }

    pub fn module(&self) -> &Module {
        &self.module
    }
    pub fn state(&self) -> &HashMap<String, Value> {
        &self.state
    }
    pub fn output_name(&self) -> String {
        self.out.capabilities().backend
    }
    pub fn capabilities(&self) -> vfd_output::Capabilities {
        self.out.capabilities()
    }

    /// Replace the module. Releases everything first.
    pub fn load(&mut self, module: Module) {
        self.release_all();
        self.module = module;
        self.state.clear();
        self.apply_initial_state();
    }

    fn apply_initial_state(&mut self) {
        let controls: Vec<Control> = self.module.controls().cloned().collect();
        for c in controls {
            match c.kind {
                ControlKind::Toggle | ControlKind::Rocker => {
                    let on = c.initial >= 0.5;
                    self.state.insert(c.id.clone(), Value::On(on));
                    if on && c.latch == LatchMode::Latch {
                        self.hold(Owner::Latch(c.id.clone()), &lines_of(&c.output), true);
                    }
                }
                ControlKind::Slider => {
                    self.state.insert(c.id.clone(), Value::Level(c.initial));
                    self.set_axis(&c, c.initial);
                }
                _ => {}
            }
        }
    }

    /// Release every line, e.g. on shutdown or module change.
    pub fn release_all(&mut self) {
        let lines: Vec<Line> = self.holds.keys().copied().collect();
        for l in lines {
            self.emit(l, false);
        }
        self.holds.clear();
    }

    /// A connection closed: drop everything it held.
    pub fn disconnect(&mut self, conn: u64) {
        let owner = Owner::Conn(conn);
        let held: Vec<Line> = self
            .holds
            .iter()
            .filter(|(_, owners)| owners.contains(&owner))
            .map(|(l, _)| *l)
            .collect();
        self.hold(owner, &held, false);
    }

    fn emit(&mut self, line: Line, down: bool) {
        let r = match line {
            Line::Joy { device, button } => self.out.button(device, button, down),
            Line::Hat { device, hat, dir } => self.out.hat(device, hat, down.then_some(dir)),
            Line::Key(k) => self.out.key(k, down),
        };
        if let Err(e) = r {
            tracing::warn!("output {line:?}: {e}");
        }
    }

    /// Add or remove `owner` on each line, emitting only on 0<->1 transitions.
    fn hold(&mut self, owner: Owner, lines: &[Line], down: bool) {
        // Press in order, release in reverse, so modifiers wrap the key.
        let ordered: Vec<Line> = if down { lines.to_vec() } else { lines.iter().rev().copied().collect() };
        for line in ordered {
            let owners = self.holds.entry(line).or_default();
            if down {
                if owners.contains(&owner) {
                    continue;
                }
                owners.push(owner.clone());
                if owners.len() == 1 {
                    self.emit(line, true);
                }
            } else if let Some(pos) = owners.iter().position(|o| o == &owner) {
                owners.remove(pos);
                if owners.is_empty() {
                    self.holds.remove(&line);
                    self.emit(line, false);
                }
            }
        }
    }

    fn timer(&mut self) -> Owner {
        self.next_timer += 1;
        Owner::Timer(self.next_timer)
    }

    /// Press now, release after [`TAP_MS`].
    fn tap(&mut self, lines: Vec<Line>, delay: Duration, fx: &mut Vec<Effect>) {
        if lines.is_empty() {
            return;
        }
        let t = self.timer();
        if delay.is_zero() {
            self.hold(t.clone(), &lines, true);
            fx.push(Effect::After(Duration::from_millis(TAP_MS), t, lines, false));
        } else {
            fx.push(Effect::After(delay, t.clone(), lines.clone(), true));
            fx.push(Effect::After(delay + Duration::from_millis(TAP_MS), t, lines, false));
        }
    }

    fn run_macro(&mut self, steps: &[MacroStep], fx: &mut Vec<Effect>) {
        let mut at = Duration::ZERO;
        for s in steps {
            let lines: Vec<Line> = s.keys.iter().copied().map(Line::Key).collect();
            let hold = Duration::from_millis(s.hold_ms.unwrap_or(TAP_MS as u32) as u64);
            if !lines.is_empty() {
                let t = self.timer();
                fx.push(Effect::After(at, t.clone(), lines.clone(), true));
                fx.push(Effect::After(at + hold, t, lines, false));
                at += hold;
            }
            at += Duration::from_millis(s.delay_ms.unwrap_or(0) as u64);
        }
    }

    /// Called by the driver when an [`Effect::After`] comes due.
    pub fn timer_fired(&mut self, owner: Owner, lines: Vec<Line>, down: bool) {
        self.hold(owner, &lines, down);
    }

    fn set_axis(&mut self, c: &Control, v: f32) {
        if let Output::Axis { device, axis, invert } = c.output {
            let v = v.clamp(0.0, 1.0);
            let v = if invert { 1.0 - v } else { v };
            if let Err(e) = self.out.axis(device, axis, v) {
                tracing::warn!("axis {}: {e}", c.id);
            }
        }
    }

    fn fired(c: &Control, what: &str) -> Effect {
        Effect::Broadcast(ServerMsg::Fired {
            label: format!("{} {} {}", c.output.short_label(), what, c.label.to_uppercase())
                .trim()
                .to_string(),
        })
    }

    /// Handle one message from connection `conn`.
    pub fn handle(&mut self, conn: u64, msg: ClientMsg) -> Vec<Effect> {
        let mut fx = Vec::new();
        let control_id = match &msg {
            ClientMsg::Press { id, .. }
            | ClientMsg::Toggle { id, .. }
            | ClientMsg::Axis { id, .. }
            | ClientMsg::Dir { id, .. } => id.clone(),
            _ => return fx,
        };
        let Some(c) = self.module.control(&control_id).cloned() else {
            fx.push(Effect::Broadcast(ServerMsg::Error { msg: format!("unknown control {control_id}") }));
            return fx;
        };
        match (c.kind, msg) {
            (ControlKind::Button, ClientMsg::Press { down: true, .. }) => {
                if let Output::Macro { steps } = &c.output {
                    self.run_macro(steps, &mut fx);
                } else {
                    self.tap(lines_of(&c.output), Duration::ZERO, &mut fx);
                }
                fx.push(Self::fired(&c, "TAP"));
            }
            (ControlKind::Hold, ClientMsg::Press { down, .. }) => {
                self.hold(Owner::Conn(conn), &lines_of(&c.output), down);
                fx.push(Self::fired(&c, if down { "DN" } else { "UP" }));
            }
            (ControlKind::Toggle | ControlKind::Rocker, ClientMsg::Toggle { on, .. }) => {
                let was = matches!(self.state.get(&c.id), Some(Value::On(true)));
                if was == on {
                    return fx;
                }
                self.state.insert(c.id.clone(), Value::On(on));
                match c.latch {
                    LatchMode::Latch => self.hold(Owner::Latch(c.id.clone()), &lines_of(&c.output), on),
                    LatchMode::Pulse => self.tap(lines_of(&c.output), Duration::ZERO, &mut fx),
                }
                fx.push(Effect::Broadcast(ServerMsg::State { id: c.id.clone(), value: Value::On(on) }));
                fx.push(Self::fired(&c, if on { "ON" } else { "OFF" }));
            }
            (ControlKind::Slider, ClientMsg::Axis { v, .. }) => {
                let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { return fx };
                self.set_axis(&c, v);
                self.state.insert(c.id.clone(), Value::Level(v));
                fx.push(Effect::Broadcast(ServerMsg::State { id: c.id.clone(), value: Value::Level(v) }));
            }
            (ControlKind::Dpad, ClientMsg::Dir { dir, down, .. }) => {
                if let Some(o) = c.dirs.as_ref().and_then(|d| d.get(dir)) {
                    let o = o.clone();
                    self.hold(Owner::Conn(conn), &lines_of(&o), down);
                    if down {
                        fx.push(Effect::Broadcast(ServerMsg::Fired {
                            label: format!("{} {:?} {}", o.short_label(), dir, c.label).to_uppercase(),
                        }));
                    }
                }
            }
            (kind, m) => {
                tracing::debug!("ignored {m:?} for {kind:?} control {}", c.id);
            }
        }
        fx
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use vfd_core::Axis;
    use vfd_output::{Capabilities, Result};

    #[derive(Clone, Default)]
    struct Rec(Arc<Mutex<Vec<String>>>);
    impl Rec {
        fn take(&self) -> Vec<String> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }
    impl OutputSink for Rec {
        fn capabilities(&self) -> Capabilities {
            Capabilities { backend: "rec".into(), ..Default::default() }
        }
        fn button(&mut self, d: u8, b: u8, down: bool) -> Result<()> {
            self.0.lock().unwrap().push(format!("j{d}b{b}{}", if down { "+" } else { "-" }));
            Ok(())
        }
        fn axis(&mut self, d: u8, a: Axis, v: f32) -> Result<()> {
            self.0.lock().unwrap().push(format!("j{d}{a:?}={v:.2}"));
            Ok(())
        }
        fn hat(&mut self, d: u8, h: u8, dir: Option<HatDir>) -> Result<()> {
            self.0.lock().unwrap().push(format!("j{d}h{h}{dir:?}"));
            Ok(())
        }
        fn key(&mut self, k: Key, down: bool) -> Result<()> {
            self.0.lock().unwrap().push(format!("{}{}", k.name(), if down { "+" } else { "-" }));
            Ok(())
        }
    }

    fn engine() -> (Engine, Rec) {
        let m = Module::from_json(include_str!("../../../modules/flight-deck.json")).unwrap();
        let rec = Rec::default();
        let e = Engine::new(m, Box::new(rec.clone()));
        rec.take();
        (e, rec)
    }

    fn run_timers(e: &mut Engine, fx: Vec<Effect>) {
        let mut timers: Vec<_> = fx
            .into_iter()
            .filter_map(|f| match f {
                Effect::After(d, o, l, down) => Some((d, o, l, down)),
                _ => None,
            })
            .collect();
        timers.sort_by_key(|t| t.0);
        for (_, o, l, down) in timers {
            e.timer_fired(o, l, down);
        }
    }

    #[test]
    fn initial_state_latches_power_and_sets_axes() {
        let m = Module::from_json(include_str!("../../../modules/flight-deck.json")).unwrap();
        let rec = Rec::default();
        let _e = Engine::new(m, Box::new(rec.clone()));
        let ev = rec.take();
        assert!(ev.contains(&"j1b1+".to_string()), "{ev:?}");
        assert!(ev.contains(&"j1Z=0.00".to_string()), "{ev:?}");
    }

    #[test]
    fn button_taps() {
        let (mut e, rec) = engine();
        let fx = e.handle(1, ClientMsg::Press { id: "reqland".into(), down: true });
        assert_eq!(rec.take(), vec!["j1b8+"]);
        run_timers(&mut e, fx);
        assert_eq!(rec.take(), vec!["j1b8-"]);
    }

    #[test]
    fn hold_is_refcounted_across_devices() {
        let (mut e, rec) = engine();
        e.handle(1, ClientMsg::Press { id: "boost".into(), down: true });
        e.handle(2, ClientMsg::Press { id: "boost".into(), down: true });
        e.handle(1, ClientMsg::Press { id: "boost".into(), down: false });
        assert_eq!(rec.take(), vec!["j1b10+"]);
        e.handle(2, ClientMsg::Press { id: "boost".into(), down: false });
        assert_eq!(rec.take(), vec!["j1b10-"]);
    }

    #[test]
    fn disconnect_releases_holds() {
        let (mut e, rec) = engine();
        e.handle(7, ClientMsg::Press { id: "boost".into(), down: true });
        e.handle(7, ClientMsg::Dir { id: "shdir".into(), dir: HatDir::Up, down: true });
        rec.take();
        e.disconnect(7);
        let ev = rec.take();
        assert!(ev.contains(&"j1b10-".to_string()));
        assert!(ev.contains(&"j1h1None".to_string()));
    }

    #[test]
    fn latch_toggle_holds_until_off_and_survives_disconnect() {
        let (mut e, rec) = engine();
        e.handle(1, ClientMsg::Toggle { id: "gear".into(), on: true });
        assert_eq!(rec.take(), vec!["j1b4+"]);
        e.disconnect(1);
        assert!(rec.take().is_empty());
        e.handle(2, ClientMsg::Toggle { id: "gear".into(), on: false });
        assert_eq!(rec.take(), vec!["j1b4-"]);
    }

    #[test]
    fn pulse_toggle_with_modifier_taps_in_order() {
        let (mut e, rec) = engine();
        let fx = e.handle(1, ClientMsg::Toggle { id: "doors".into(), on: true });
        assert_eq!(rec.take(), vec!["lalt+", "d+"]);
        run_timers(&mut e, fx);
        assert_eq!(rec.take(), vec!["d-", "lalt-"]);
        assert_eq!(e.state().get("doors"), Some(&Value::On(true)));
    }

    #[test]
    fn slider_sets_axis_and_broadcasts() {
        let (mut e, rec) = engine();
        let fx = e.handle(1, ClientMsg::Axis { id: "thr".into(), v: 0.72 });
        assert_eq!(rec.take(), vec!["j1Z=0.72"]);
        assert!(fx.iter().any(|f| matches!(f, Effect::Broadcast(ServerMsg::State { .. }))));
        e.handle(1, ClientMsg::Axis { id: "thr".into(), v: f32::NAN });
        assert!(rec.take().is_empty());
    }

    #[test]
    fn wrong_message_kind_is_ignored() {
        let (mut e, rec) = engine();
        e.handle(1, ClientMsg::Axis { id: "gear".into(), v: 1.0 });
        assert!(rec.take().is_empty());
    }
}
