//! Star Citizen game state for Phosphor VFD.
//!
//! The game can host an undocumented local gRPC service,
//! `sc.game.telemetry.v1.GameTelemetryService`, that streams ship and pilot
//! state about 20 times a second. [`spawn`] finds the game's schema, connects,
//! and sends flattened [`Signal`]s. It retries quietly while the game is not
//! running and never sends anything to the game.
//!
//! Enable it in the game (switches may change with any patch):
//! * LIVE 4.10: environment variable `GRPC_CLIENT_SERVER_ENABLED=true`
//!   before starting the RSI Launcher (in the Wine launch script on Linux).
//! * PTU 5.0: `server.game.telemetry.enabled=1` in `USER.cfg`.

pub mod client;
pub mod flatten;
mod mock;
pub mod schema;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::mpsc;
use vfd_core::protocol::Signal;

/// Ports the game has been seen on. `GRPC_CLIENT_SERVER_PORT` sets it.
pub const DEFAULT_PORTS: &[u16] = &[2942, 50051];

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Off,
    Game,
    /// Synthetic data for testing panels without the game.
    Mock,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub mode: Mode,
    pub ports: Vec<u16>,
    /// Where the extracted schema is cached.
    pub cache_dir: PathBuf,
    /// Use this exe instead of searching.
    pub exe: Option<PathBuf>,
}

impl Config {
    /// Reads `VFD_TELEMETRY` (`off`, `mock`, default on), `VFD_TELEMETRY_PORT`
    /// and `SC_EXE`.
    pub fn from_env(cache_dir: PathBuf) -> Self {
        let mode = match std::env::var("VFD_TELEMETRY").as_deref() {
            Ok("off") | Ok("0") => Mode::Off,
            Ok("mock") => Mode::Mock,
            _ => Mode::Game,
        };
        let mut ports: Vec<u16> = std::env::var("VFD_TELEMETRY_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .into_iter()
            .collect();
        ports.extend_from_slice(DEFAULT_PORTS);
        Config {
            mode,
            ports,
            cache_dir,
            exe: std::env::var_os("SC_EXE").map(PathBuf::from),
        }
    }
}

/// Link state shown in the host and on panels.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Status {
    /// "off", "no-game", "searching", "waiting" or "live" ("mock" in mock mode).
    pub state: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub enum Event {
    Status(Status),
    /// Every signal in the latest frame.
    Frame {
        /// Short names such as `gear` or `shield.0` (see [`flatten::aliases`]).
        aliases: HashMap<String, Signal>,
        /// Full dotted paths of the game's schema, for advanced bindings.
        raw: HashMap<String, Signal>,
    },
    /// A game event for the log strip, e.g. `ACTOR ENTER SEAT`.
    Log(String),
}

/// Start watching for the game. Events stop when the receiver is dropped.
pub fn spawn(cfg: Config) -> mpsc::Receiver<Event> {
    let (tx, rx) = mpsc::channel(64);
    tokio::spawn(async move {
        match cfg.mode {
            Mode::Off => {
                let _ = tx.send(status("off", "Telemetry is switched off.")).await;
            }
            Mode::Mock => mock::run(tx).await,
            Mode::Game => run(cfg, tx).await,
        }
    });
    rx
}

fn status(state: &str, detail: &str) -> Event {
    Event::Status(Status {
        state: state.into(),
        detail: detail.into(),
    })
}

async fn run(cfg: Config, tx: mpsc::Sender<Event>) {
    let mut last_state = String::new();
    let mut say = |state: &str, detail: String| {
        let changed = last_state != state;
        last_state = state.to_string();
        changed.then(|| status(state, &detail))
    };
    loop {
        if tx.is_closed() {
            return;
        }
        // 1. schema from the newest StarCitizen.exe
        let exe = match cfg.exe.clone().map(Ok).unwrap_or_else(schema::find_exe) {
            Ok(e) => e,
            Err(e) => {
                if let Some(ev) = say("no-game", e.to_string()) {
                    let _ = tx.send(ev).await;
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
                continue;
            }
        };
        let cache = cfg.cache_dir.clone();
        let exe2 = exe.clone();
        let pool = match tokio::task::spawn_blocking(move || schema::load(&exe2, &cache)).await {
            Ok(Ok(p)) => p,
            Ok(Err(e)) => {
                if let Some(ev) = say("no-game", e.to_string()) {
                    let _ = tx.send(ev).await;
                }
                tokio::time::sleep(Duration::from_secs(60)).await;
                continue;
            }
            Err(_) => return,
        };

        // 2. find the service
        let mut frames = None;
        for &port in &cfg.ports {
            if let Ok(f) = client::open(&pool, port).await {
                frames = Some((port, f));
                break;
            }
        }
        let Some((port, mut frames)) = frames else {
            let hint = format!(
                "Game telemetry not reachable on port {}. Start the game with GRPC_CLIENT_SERVER_ENABLED=true (LIVE) or server.game.telemetry.enabled=1 in USER.cfg (PTU).",
                cfg.ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("/")
            );
            if let Some(ev) = say("searching", hint) {
                let _ = tx.send(ev).await;
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };

        // 3. read frames
        if let Some(ev) = say(
            "waiting",
            format!("Connected on port {port}. Frames start once your character is in the world."),
        ) {
            let _ = tx.send(ev).await;
        }
        let mut names = flatten::EnumNames::default();
        loop {
            match tokio::time::timeout(Duration::from_secs(3), frames.message()).await {
                Ok(Ok(Some(msg))) => {
                    if let Some(ev) = say("live", format!("Live on port {port}.")) {
                        let _ = tx.send(ev).await;
                    }
                    let flat = flatten::flatten(&msg, &mut names);
                    for e in flatten::events(&flat) {
                        let _ = tx.send(Event::Log(e)).await;
                    }
                    let aliases = flatten::aliases(&flat);
                    if tx
                        .send(Event::Frame {
                            aliases,
                            raw: flat.into_iter().collect(),
                        })
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
                Ok(Ok(None)) | Ok(Err(_)) => break,
                Err(_) => {
                    if let Some(ev) = say(
                        "waiting",
                        format!("Connected on port {port}, no frames. Load into the world."),
                    ) {
                        let _ = tx.send(ev).await;
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

#[cfg(test)]
mod tests;
