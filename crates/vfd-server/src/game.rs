//! Game telemetry fan-out: keeps the current signals and sends panels only
//! what changed, at most 10 times a second.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, mpsc};
use vfd_core::protocol::{ServerMsg, Signal};
use vfd_core::Module;
use vfd_telemetry::{Event, Status};

const MIN_GAP: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct Game {
    /// What panels have been told.
    pub signals: HashMap<String, Signal>,
    pub status: Option<Status>,
    /// Raw schema paths the active module binds to; sent besides the aliases.
    pub watched: HashSet<String>,
}

impl Game {
    pub fn state(&self) -> String {
        self.status
            .as_ref()
            .map(|s| s.state.clone())
            .unwrap_or_else(|| "off".into())
    }

    pub fn watch(&mut self, m: &Module) {
        self.watched = watched(m);
    }
}

pub fn watched(m: &Module) -> HashSet<String> {
    m.pages
        .iter()
        .flat_map(|p| &p.controls)
        .filter_map(|c| c.feedback.as_ref())
        .map(|f| f.signal.clone())
        .collect()
}

/// Numbers are rounded so idle noise does not cause traffic.
pub fn quantize(s: Signal) -> Signal {
    match s {
        Signal::Num(n) if n.is_finite() => {
            let step = if n.abs() >= 100.0 {
                1.0
            } else if n.abs() >= 1.0 {
                0.01
            } else {
                0.001
            };
            Signal::Num((n / step).round() * step)
        }
        other => other,
    }
}

/// Compare `next` with what panels know; update `known` and return the delta.
pub fn diff(
    known: &mut HashMap<String, Signal>,
    next: HashMap<String, Signal>,
) -> Option<ServerMsg> {
    let gone: Vec<String> = known
        .keys()
        .filter(|k| !next.contains_key(*k))
        .cloned()
        .collect();
    for k in &gone {
        known.remove(k);
    }
    let mut values = HashMap::new();
    for (k, v) in next {
        if known.get(&k) != Some(&v) {
            known.insert(k.clone(), v.clone());
            values.insert(k, v);
        }
    }
    (!values.is_empty() || !gone.is_empty()).then_some(ServerMsg::Signals { values, gone })
}

pub async fn run(
    mut rx: mpsc::Receiver<Event>,
    game: Arc<Mutex<Game>>,
    events: broadcast::Sender<ServerMsg>,
) {
    let mut last = Instant::now() - MIN_GAP;
    while let Some(ev) = rx.recv().await {
        match ev {
            Event::Status(st) => {
                tracing::info!("telemetry: {} ({})", st.state, st.detail);
                let mut g = game.lock().expect("game lock");
                let live = st.state == "live" || st.state == "mock";
                g.status = Some(st.clone());
                let mut out = vec![ServerMsg::Game { state: st.state }];
                if !live {
                    if let Some(m) = diff(&mut g.signals, HashMap::new()) {
                        out.push(m);
                    }
                }
                drop(g);
                for m in out {
                    let _ = events.send(m);
                }
            }
            Event::Frame { aliases, raw } => {
                if last.elapsed() < MIN_GAP {
                    continue;
                }
                last = Instant::now();
                let mut g = game.lock().expect("game lock");
                let mut next: HashMap<String, Signal> =
                    aliases.into_iter().map(|(k, v)| (k, quantize(v))).collect();
                for (k, v) in raw {
                    if g.watched.contains(&k) {
                        next.insert(k, quantize(v));
                    }
                }
                let msg = diff(&mut g.signals, next);
                drop(g);
                if let Some(m) = msg {
                    let _ = events.send(m);
                }
            }
            Event::Log(line) => {
                let _ = events.send(ServerMsg::Fired {
                    label: format!("SC {line}"),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_only_and_gone() {
        let mut known = HashMap::new();
        let f = |pairs: &[(&str, Signal)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect()
        };
        let a = diff(
            &mut known,
            f(&[
                ("gear", Signal::Text("deployed".into())),
                ("fuel", Signal::Num(0.5)),
            ]),
        );
        assert!(matches!(a, Some(ServerMsg::Signals { ref values, .. }) if values.len() == 2));
        assert!(diff(
            &mut known,
            f(&[
                ("gear", Signal::Text("deployed".into())),
                ("fuel", Signal::Num(0.5))
            ])
        )
        .is_none());
        let Some(ServerMsg::Signals { values, gone }) =
            diff(&mut known, f(&[("fuel", Signal::Num(0.4))]))
        else {
            panic!()
        };
        assert_eq!(values.len(), 1);
        assert_eq!(gone, vec!["gear".to_string()]);
    }

    #[test]
    fn quantize_rounds_noise() {
        assert_eq!(quantize(Signal::Num(0.50004)), Signal::Num(0.5));
        assert_eq!(quantize(Signal::Num(212.4)), Signal::Num(212.0));
        assert_eq!(quantize(Signal::Bool(true)), Signal::Bool(true));
    }
}
