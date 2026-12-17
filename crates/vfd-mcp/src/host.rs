//! Talks to a running Phosphor VFD host over its panel WebSocket, the same way
//! the editor does. The MCP server pairs like a device named "Claude (MCP)":
//! the first time, approve it in the host window (DEVICES).

use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tungstenite::{Message, WebSocket};

pub const DEVICE_NAME: &str = "Claude (MCP)";
/// How long to wait for someone to approve this device on the host.
const APPROVAL_WAIT: Duration = Duration::from_secs(90);

pub struct Host {
    dir: PathBuf,
    port: u16,
}

pub struct Session {
    ws: WebSocket<TcpStream>,
    pub welcome: Value,
}

impl Host {
    pub fn new(dir: &Path, port: u16) -> Host {
        Host {
            dir: dir.to_path_buf(),
            port,
        }
    }

    /// True when something listens on the host port.
    pub fn running(&self) -> bool {
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
    }

    fn token(&self) -> String {
        let path = self.dir.join("mcp-token");
        if let Ok(t) = std::fs::read_to_string(&path) {
            let t = t.trim().to_string();
            if t.len() >= 16 {
                return t;
            }
        }
        let mut b = [0u8; 16];
        let _ = getrandom::fill(&mut b);
        let t: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let _ = std::fs::write(&path, &t);
        t
    }

    /// Connect and say hello. Waits for approval if the host asks for it.
    pub fn connect(&self) -> Result<Session, String> {
        if !self.running() {
            return Err(format!(
                "the Phosphor VFD host is not running on port {}",
                self.port
            ));
        }
        let key = std::fs::read_to_string(self.dir.join("access-key"))
            .map_err(|_| "no access-key in the config folder; start the host once".to_string())?;
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        let stream =
            TcpStream::connect_timeout(&addr, Duration::from_secs(2)).map_err(|e| e.to_string())?;
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(|e| e.to_string())?;
        let url = format!("ws://127.0.0.1:{}/ws", self.port);
        let (mut ws, _) =
            tungstenite::client(url.as_str(), stream).map_err(|e| format!("websocket: {e}"))?;
        send(
            &mut ws,
            &json!({"t":"hello","key":key.trim(),"device":DEVICE_NAME,"token":self.token()}),
        )?;
        let deadline = Instant::now() + APPROVAL_WAIT;
        loop {
            let m = recv(&mut ws, deadline)?;
            match m.get("t").and_then(|t| t.as_str()) {
                Some("welcome") => return Ok(Session { ws, welcome: m }),
                Some("pending") => {
                    eprintln!("phosphor-vfd-mcp: approve \"{DEVICE_NAME}\" in the host window");
                }
                Some("error") => {
                    let msg = m.get("msg").and_then(|x| x.as_str()).unwrap_or("error");
                    return Err(match msg {
                        "denied" => format!("the host denied \"{DEVICE_NAME}\""),
                        "bad key" => "the access key does not match the running host".into(),
                        other => other.to_string(),
                    });
                }
                _ => {}
            }
        }
    }
}

fn send(ws: &mut WebSocket<TcpStream>, v: &Value) -> Result<(), String> {
    ws.send(Message::text(v.to_string()))
        .map_err(|e| format!("websocket send: {e}"))
}

fn recv(ws: &mut WebSocket<TcpStream>, deadline: Instant) -> Result<Value, String> {
    loop {
        if Instant::now() > deadline {
            return Err(format!(
                "timed out waiting for the host; if it asks, approve \"{DEVICE_NAME}\" in its DEVICES page and try again"
            ));
        }
        match ws.read() {
            Ok(Message::Text(t)) => {
                if let Ok(v) = serde_json::from_str::<Value>(&t) {
                    return Ok(v);
                }
            }
            Ok(Message::Close(_)) => return Err("the host closed the connection".into()),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(e) => return Err(format!("websocket: {e}")),
        }
    }
}

impl Session {
    /// Wait for a reply of one of `kinds`, skipping broadcasts.
    fn reply(&mut self, kinds: &[&str]) -> Result<Value, String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let m = recv(&mut self.ws, deadline)?;
            let t = m.get("t").and_then(|t| t.as_str()).unwrap_or("");
            if t == "error" {
                return Err(m
                    .get("msg")
                    .and_then(|x| x.as_str())
                    .unwrap_or("error")
                    .to_string());
            }
            if kinds.contains(&t) {
                return Ok(m);
            }
        }
    }

    /// Store a module on the host and, with `activate`, load it on every panel.
    pub fn save(&mut self, module: &vfd_core::Module, activate: bool) -> Result<String, String> {
        send(
            &mut self.ws,
            &json!({"t":"save_module","module":module,"activate":activate}),
        )?;
        let r = self.reply(&["saved"])?;
        Ok(r.get("id")
            .and_then(|i| i.as_str())
            .unwrap_or("")
            .to_string())
    }

    /// Fire an output after `delay_ms` (bind helper). The host answers nothing.
    pub fn test(&mut self, output: &Value, delay_ms: u32) -> Result<(), String> {
        send(
            &mut self.ws,
            &json!({"t":"test","output":output,"delay_ms":delay_ms}),
        )
    }

    pub fn close(mut self) {
        let _ = self.ws.close(None);
        let _ = self.ws.flush();
    }
}
