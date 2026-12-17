//! Phosphor VFD host server.
//!
//! [`start`] binds the HTTP server, spawns the engine task and returns a
//! [`ServerHandle`]. The Tauri host and the `vfd-headless` binary both use it.

pub mod devices;
pub mod engine;
pub mod game;
pub mod library;
pub mod net;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use rust_embed::RustEmbed;
use tokio::sync::{broadcast, mpsc, oneshot};
use vfd_core::protocol::{ClientMsg, ServerMsg, Value};
use vfd_core::Module;
use vfd_output::{Capabilities, OutputSink};

use devices::{Admission, DeviceList, Devices};
use engine::{Effect, Engine, Line, Owner};
pub use engine::{Monitor, TestCmd};

pub const DEFAULT_PORT: u16 = 7766;
pub const BUNDLED_MODULE: &str = include_str!("../../../modules/flight-deck.json");

#[derive(RustEmbed)]
#[folder = "../../panel/dist"]
struct Panel;

pub struct Config {
    pub bind: SocketAddr,
    pub access_key: String,
    pub host_name: String,
    pub module: Module,
    /// New devices must be approved in the host window.
    pub require_approval: bool,
    /// Where approved devices are stored. `None` keeps them in memory.
    pub devices_file: Option<std::path::PathBuf>,
    /// Module library for the editor. `None` disables saving.
    pub library: Option<library::Library>,
    /// Star Citizen telemetry. `None` keeps it off.
    pub telemetry: Option<vfd_telemetry::Config>,
}

impl Config {
    pub fn new(port: u16, access_key: String) -> Self {
        Config {
            bind: SocketAddr::from(([0, 0, 0, 0], port)),
            access_key,
            host_name: host_name(),
            module: Module::from_json(BUNDLED_MODULE).expect("bundled module is valid"),
            require_approval: false,
            devices_file: None,
            library: None,
            telemetry: None,
        }
    }
}

pub fn host_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "phosphor-host".into())
}

/// Random URL-safe key, 20 characters (~100 bits).
pub fn new_access_key() -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut buf = [0u8; 20];
    getrandom::fill(&mut buf).expect("OS random source");
    buf.iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect()
}

fn keys_match(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

enum Cmd {
    Client(u64, ClientMsg),
    Disconnect(u64),
    Timer(Owner, Vec<Line>, bool),
    AxisTimer(u8, vfd_core::Axis, f32),
    Test(TestCmd),
    Monitor(oneshot::Sender<Monitor>),
    Snapshot(oneshot::Sender<Snapshot>),
    Load(Box<Module>),
    Shutdown(oneshot::Sender<()>),
}

#[derive(Clone)]
struct Snapshot {
    module: Module,
    state: HashMap<String, Value>,
    output: String,
    caps: Capabilities,
}

#[derive(Clone)]
struct App {
    tx: mpsc::Sender<Cmd>,
    events: broadcast::Sender<ServerMsg>,
    key: Arc<str>,
    host: Arc<str>,
    next_conn: Arc<std::sync::atomic::AtomicU64>,
    clients: Arc<std::sync::atomic::AtomicUsize>,
    devices: Arc<Mutex<Devices>>,
    /// Device tokens whose connections must close (forgotten devices).
    kick: broadcast::Sender<String>,
    library: Option<Arc<library::Library>>,
    game: Arc<Mutex<game::Game>>,
}

/// How long a new device may wait for approval.
const APPROVAL_TIMEOUT: Duration = Duration::from_secs(120);

/// Running server. Dropping it does not stop the server; call [`ServerHandle::shutdown`].
#[derive(Clone)]
pub struct ServerHandle {
    pub addr: SocketAddr,
    pub access_key: String,
    app: App,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Status {
    pub host: String,
    pub port: u16,
    pub clients: usize,
    pub module: String,
    pub output: String,
    pub joystick: Option<String>,
    pub keyboard: Option<String>,
    pub buttons: u8,
}

impl ServerHandle {
    pub async fn status(&self) -> Option<Status> {
        let (tx, rx) = oneshot::channel();
        self.app.tx.send(Cmd::Snapshot(tx)).await.ok()?;
        let s = rx.await.ok()?;
        Some(Status {
            host: self.app.host.to_string(),
            port: self.addr.port(),
            clients: self.app.clients.load(std::sync::atomic::Ordering::Relaxed),
            module: s.module.name.clone(),
            output: s.output,
            joystick: s.caps.joystick,
            keyboard: s.caps.keyboard,
            buttons: s.caps.buttons,
        })
    }

    pub fn links(&self) -> net::Links {
        net::links(self.addr.port(), &self.access_key)
    }

    /// Telemetry link state and a hint for the host window.
    pub fn telemetry_status(&self) -> vfd_telemetry::Status {
        let g = self.app.game.lock().expect("game lock");
        g.status.clone().unwrap_or(vfd_telemetry::Status {
            state: "off".into(),
            detail: "Telemetry is switched off.".into(),
        })
    }

    /// Current game signals, for the editor's signal picker.
    pub fn signal_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .app
            .game
            .lock()
            .expect("game lock")
            .signals
            .keys()
            .cloned()
            .collect();
        v.sort();
        v
    }

    pub fn library(&self) -> Option<Arc<library::Library>> {
        self.app.library.clone()
    }

    /// Trust a device token for this run (the host's own editor). Returns the editor URL.
    pub fn editor_url(&self) -> String {
        let token = new_access_key() + &new_access_key();
        self.app
            .devices
            .lock()
            .expect("devices lock")
            .trust(&token, "host editor");
        format!(
            "http://127.0.0.1:{}/editor?k={}&t={}",
            self.addr.port(),
            self.access_key,
            token
        )
    }

    pub fn devices(&self) -> DeviceList {
        self.app.devices.lock().expect("devices lock").list()
    }

    /// Approve or deny a waiting device by its short id.
    pub fn decide_device(&self, id: &str, approve: bool) -> bool {
        self.app
            .devices
            .lock()
            .expect("devices lock")
            .decide(id, approve)
    }

    /// Remove an approved device and close its connections.
    pub fn forget_device(&self, id: &str) -> bool {
        let token = self.app.devices.lock().expect("devices lock").forget(id);
        if let Some(t) = &token {
            let _ = self.app.kick.send(t.clone());
        }
        token.is_some()
    }

    pub fn set_require_approval(&self, on: bool) {
        self.app
            .devices
            .lock()
            .expect("devices lock")
            .set_require(on);
    }

    /// Fires whenever the number of devices waiting for approval changes.
    pub fn watch_pending(&self) -> tokio::sync::watch::Receiver<usize> {
        self.app
            .devices
            .lock()
            .expect("devices lock")
            .watch_pending()
    }

    /// Fire an output from the host's test page.
    pub async fn test(&self, t: TestCmd) {
        let _ = self.app.tx.send(Cmd::Test(t)).await;
    }

    /// Current held buttons, keys and axis values.
    pub async fn monitor(&self) -> Option<Monitor> {
        let (tx, rx) = oneshot::channel();
        self.app.tx.send(Cmd::Monitor(tx)).await.ok()?;
        rx.await.ok()
    }

    /// Replace the active module on every connected panel.
    pub async fn load_module(&self, module: Module) {
        let _ = self.app.tx.send(Cmd::Load(Box::new(module))).await;
    }

    /// Release every held output, then stop the engine.
    pub async fn shutdown(&self) {
        let (tx, rx) = oneshot::channel();
        if self.app.tx.send(Cmd::Shutdown(tx)).await.is_ok() {
            let _ = rx.await;
        }
    }
}

/// Bind and serve. Returns once the socket is listening.
pub async fn start(config: Config, out: Box<dyn OutputSink>) -> std::io::Result<ServerHandle> {
    let (tx, rx) = mpsc::channel(1024);
    let (events, _) = broadcast::channel(256);
    let game = Arc::new(Mutex::new(game::Game::default()));
    game.lock().expect("game lock").watch(&config.module);
    if let Some(t) = config.telemetry {
        tokio::spawn(game::run(
            vfd_telemetry::spawn(t),
            game.clone(),
            events.clone(),
        ));
    }
    let engine = Engine::new(config.module, out);
    tokio::spawn(run_engine(
        engine,
        rx,
        tx.clone(),
        events.clone(),
        game.clone(),
    ));

    let app = App {
        tx,
        events,
        key: config.access_key.clone().into(),
        host: config.host_name.into(),
        next_conn: Arc::new(1.into()),
        clients: Arc::new(0.into()),
        devices: Arc::new(Mutex::new(Devices::new(
            config.require_approval,
            config.devices_file,
        ))),
        kick: broadcast::channel(16).0,
        library: config.library.map(Arc::new),
        game,
    };
    let router = Router::new()
        .route("/ws", get(ws_upgrade))
        .route("/api/info", get(info))
        .route("/components/{file}", get(component_file))
        .fallback(static_file)
        .with_state(app.clone());

    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, router).await {
            tracing::error!("server stopped: {e}");
        }
    });
    tracing::info!("listening on {addr}");
    Ok(ServerHandle {
        addr,
        access_key: config.access_key,
        app,
    })
}

async fn run_engine(
    mut engine: Engine,
    mut rx: mpsc::Receiver<Cmd>,
    tx: mpsc::Sender<Cmd>,
    events: broadcast::Sender<ServerMsg>,
    game: Arc<Mutex<game::Game>>,
) {
    while let Some(cmd) = rx.recv().await {
        let fx = match cmd {
            Cmd::Client(conn, msg) => engine.handle(conn, msg),
            Cmd::Disconnect(conn) => {
                engine.disconnect(conn);
                vec![]
            }
            Cmd::Timer(owner, lines, down) => {
                engine.timer_fired(owner, lines, down);
                vec![]
            }
            Cmd::AxisTimer(d, a, v) => {
                engine.axis_fired(d, a, v);
                vec![]
            }
            Cmd::Test(t) => engine.test(t),
            Cmd::Monitor(reply) => {
                let _ = reply.send(engine.monitor());
                vec![]
            }
            Cmd::Snapshot(reply) => {
                let _ = reply.send(Snapshot {
                    module: engine.module().clone(),
                    state: engine.state().clone(),
                    output: engine.output_name(),
                    caps: engine.capabilities(),
                });
                vec![]
            }
            Cmd::Load(m) => {
                engine.load(*m);
                game.lock().expect("game lock").watch(engine.module());
                vec![Effect::Broadcast(ServerMsg::Module {
                    module: Box::new(engine.module().clone()),
                    state: engine.state().clone(),
                })]
            }
            Cmd::Shutdown(done) => {
                engine.release_all();
                let _ = done.send(());
                return;
            }
        };
        for f in fx {
            match f {
                Effect::Broadcast(m) => {
                    let _ = events.send(m);
                }
                Effect::AxisAfter(delay, d, a, v) => {
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(delay).await;
                        let _ = tx.send(Cmd::AxisTimer(d, a, v)).await;
                    });
                }
                Effect::After(delay, owner, lines, down) => {
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(delay).await;
                        let _ = tx.send(Cmd::Timer(owner, lines, down)).await;
                    });
                }
            }
        }
    }
}

async fn info(State(app): State<App>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "phosphor-vfd",
        "version": env!("CARGO_PKG_VERSION"),
        "host": &*app.host,
    }))
}

async fn static_file(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let (file, path) = match Panel::get(path) {
        Some(f) if !path.is_empty() => (f, path),
        _ => match Panel::get("index.html") {
            Some(f) => (f, "index.html"),
            None => return StatusCode::NOT_FOUND.into_response(),
        },
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let cache = if path == "index.html" || path == "sw.js" {
        "no-cache"
    } else {
        "public, max-age=31536000, immutable"
    };
    (
        [
            (header::CONTENT_TYPE, mime.as_ref().to_string()),
            (header::CACHE_CONTROL, cache.to_string()),
        ],
        file.data.into_owned(),
    )
        .into_response()
}

/// Runtime components from the library's `components/` folder. Never cached,
/// so a saved component shows on the next module load.
async fn component_file(
    axum::extract::Path(file): axum::extract::Path<String>,
    State(app): State<App>,
) -> Response {
    let Some(bytes) = app.library.as_ref().and_then(|l| l.component_file(&file)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = if file.ends_with(".css") {
        "text/css; charset=utf-8"
    } else {
        "text/javascript; charset=utf-8"
    };
    (
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (header::CACHE_CONTROL, "no-cache".to_string()),
        ],
        bytes,
    )
        .into_response()
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(app): State<App>) -> Response {
    ws.max_message_size(64 * 1024)
        .on_upgrade(move |socket| client(socket, app))
}

fn encode(m: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(m).expect("serialisable").into())
}

async fn client(socket: WebSocket, app: App) {
    use std::sync::atomic::Ordering;
    let (mut sink, mut stream) = socket.split();

    // 1. hello with the access key, within 5 s
    let hello = tokio::time::timeout(Duration::from_secs(5), stream.next()).await;
    let (device, token) = match hello {
        Ok(Some(Ok(Message::Text(t)))) => match serde_json::from_str::<ClientMsg>(&t) {
            Ok(ClientMsg::Hello { key, device, token }) if keys_match(&key, &app.key) => {
                (device, token)
            }
            Ok(ClientMsg::Hello { .. }) => {
                let _ = sink
                    .send(encode(&ServerMsg::Error {
                        msg: "bad key".into(),
                    }))
                    .await;
                return;
            }
            _ => return,
        },
        _ => return,
    };
    if token.len() < 16 || token.len() > 128 {
        let _ = sink
            .send(encode(&ServerMsg::Error {
                msg: "update panel".into(),
            }))
            .await;
        return;
    }

    // 2. approval, if this device is new
    let admission = app
        .devices
        .lock()
        .expect("devices lock")
        .admit(&token, &device);
    if let Admission::Wait(decision) = admission {
        tracing::info!("device {device:?} waiting for approval");
        let id = devices::short_id(&token);
        if sink.send(encode(&ServerMsg::Pending { id })).await.is_err() {
            app.devices.lock().expect("devices lock").abandon(&token);
            return;
        }
        let verdict = tokio::select! {
            d = decision => d.unwrap_or(false),
            _ = tokio::time::sleep(APPROVAL_TIMEOUT) => false,
            // The panel closed or sent something while waiting.
            _ = async { while let Some(Ok(m)) = stream.next().await { if matches!(m, Message::Close(_)) { break } } } => false,
        };
        if !verdict {
            app.devices.lock().expect("devices lock").abandon(&token);
            let _ = sink
                .send(encode(&ServerMsg::Error {
                    msg: "denied".into(),
                }))
                .await;
            return;
        }
    }
    app.devices.lock().expect("devices lock").connected(&token);

    let conn = app.next_conn.fetch_add(1, Ordering::Relaxed);
    app.clients.fetch_add(1, Ordering::Relaxed);
    tracing::info!("device {device:?} connected (#{conn})");

    // Everything below runs inside this block so the cleanup after it always runs.
    'session: {
        // 3. welcome with module and current state
        let (tx, rx) = oneshot::channel();
        if app.tx.send(Cmd::Snapshot(tx)).await.is_err() {
            break 'session;
        }
        let Ok(snap) = rx.await else { break 'session };
        let mut events = app.events.subscribe();
        let (signals, game) = {
            let g = app.game.lock().expect("game lock");
            (g.signals.clone(), g.state())
        };
        let welcome = ServerMsg::Welcome {
            host: app.host.to_string(),
            output: snap.output,
            module: Box::new(snap.module),
            state: snap.state,
            signals,
            game,
        };
        if sink.send(encode(&welcome)).await.is_err() {
            break 'session;
        }

        // 4. pump both directions
        let mut kick = app.kick.subscribe();
        loop {
            tokio::select! {
                k = kick.recv() => {
                    if matches!(k, Ok(ref t) if *t == token) {
                        let _ = sink.send(encode(&ServerMsg::Error { msg: "denied".into() })).await;
                        break;
                    }
                }
                incoming = stream.next() => {
                    let Some(Ok(msg)) = incoming else { break };
                    let text = match msg {
                        Message::Text(t) => t,
                        Message::Close(_) => break,
                        _ => continue,
                    };
                    match serde_json::from_str::<ClientMsg>(&text) {
                        Ok(ClientMsg::Ping { n }) => {
                            if sink.send(encode(&ServerMsg::Pong { n })).await.is_err() { break }
                        }
                        Ok(ClientMsg::Hello { .. }) => {}
                        Ok(ClientMsg::Test { output, delay_ms }) => {
                            let _ = app.tx.send(Cmd::Test(TestCmd { output, delay_ms, value: None })).await;
                        }
                        Ok(m @ (ClientMsg::ListModules | ClientMsg::GetModule { .. } | ClientMsg::SaveModule { .. })) => {
                            let reply = editor_request(&app, m).await;
                            if sink.send(encode(&reply)).await.is_err() { break }
                        }
                        Ok(m) => { if app.tx.send(Cmd::Client(conn, m)).await.is_err() { break } }
                        Err(e) => tracing::debug!("bad message from #{conn}: {e}"),
                    }
                }
                ev = events.recv() => {
                    match ev {
                        Ok(m) => if sink.send(encode(&m)).await.is_err() { break },
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(_) => break,
                    }
                }
            }
        }
    }
    let _ = app.tx.send(Cmd::Disconnect(conn)).await;
    app.clients.fetch_sub(1, Ordering::Relaxed);
    app.devices
        .lock()
        .expect("devices lock")
        .disconnected(&token);
    tracing::info!("device {device:?} disconnected (#{conn})");
}

/// Library requests from the editor. Answers only the asking connection.
async fn editor_request(app: &App, msg: ClientMsg) -> ServerMsg {
    let Some(lib) = app.library.clone() else {
        return ServerMsg::Error {
            msg: "this host has no module library".into(),
        };
    };
    let err = |e: library::LibraryError| ServerMsg::Error { msg: e.to_string() };
    match msg {
        ClientMsg::ListModules => ServerMsg::Modules {
            active: lib.active_id(),
            modules: lib.list(),
        },
        ClientMsg::GetModule { id } => match lib.get(&id) {
            Ok(m) => ServerMsg::ModuleData {
                module: Box::new(m),
            },
            Err(e) => err(e),
        },
        ClientMsg::SaveModule { module, activate } => {
            let mut m = *module;
            m.id = library::safe_id(&m.id);
            if let Err(e) = lib.save(&m) {
                return err(e);
            }
            if activate {
                match lib.set_active(&m.id) {
                    Ok(m) => {
                        let _ = app.tx.send(Cmd::Load(Box::new(m))).await;
                    }
                    Err(e) => return err(e),
                }
            }
            ServerMsg::Saved { id: m.id }
        }
        _ => ServerMsg::Error {
            msg: "unexpected request".into(),
        },
    }
}
