//! End-to-end: real server on a random port, real WebSocket client.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use vfd_core::{Axis, HatDir, Key};
use vfd_output::{Capabilities, OutputSink, Result};
use vfd_server::{start, Config};

#[derive(Clone, Default)]
struct Rec(Arc<Mutex<Vec<String>>>);
impl OutputSink for Rec {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            backend: "rec".into(),
            ..Default::default()
        }
    }
    fn button(&mut self, _: u8, b: u8, down: bool) -> Result<()> {
        self.0
            .lock()
            .unwrap()
            .push(format!("b{b}{}", if down { "+" } else { "-" }));
        Ok(())
    }
    fn axis(&mut self, _: u8, a: Axis, v: f32) -> Result<()> {
        self.0.lock().unwrap().push(format!("{a:?}={v:.2}"));
        Ok(())
    }
    fn hat(&mut self, _: u8, _: u8, _: Option<HatDir>) -> Result<()> {
        Ok(())
    }
    fn key(&mut self, _: Key, _: bool) -> Result<()> {
        Ok(())
    }
}

async fn next_json(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> serde_json::Value {
    loop {
        let m = tokio::time::timeout(Duration::from_secs(3), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let Message::Text(t) = m {
            return serde_json::from_str(&t).unwrap();
        }
    }
}

#[tokio::test]
async fn hello_press_and_bad_key() {
    let rec = Rec::default();
    let mut cfg = Config::new(0, "testkey-testkey-1234".into());
    cfg.bind = "127.0.0.1:0".parse().unwrap();
    let server = start(cfg, Box::new(rec.clone())).await.unwrap();
    let url = format!("ws://{}/ws", server.addr);

    // wrong key is rejected
    let (mut bad, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    bad.send(Message::text(r#"{"t":"hello","key":"nope","device":"x"}"#))
        .await
        .unwrap();
    assert_eq!(next_json(&mut bad).await["msg"], "bad key");

    // right key gets the module
    let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    ws.send(Message::text(r#"{"t":"hello","key":"testkey-testkey-1234","device":"test","token":"tok-0123456789abcdef"}"#))
        .await
        .unwrap();
    let welcome = next_json(&mut ws).await;
    assert_eq!(welcome["t"], "welcome");
    assert_eq!(welcome["module"]["id"], "phosphor.flight-deck");
    assert_eq!(welcome["state"]["power"], true);

    ws.send(Message::text(r#"{"t":"ping","n":7}"#))
        .await
        .unwrap();
    assert_eq!(next_json(&mut ws).await["n"], 7);

    rec.0.lock().unwrap().clear();
    ws.send(Message::text(r#"{"t":"press","id":"boost","down":true}"#))
        .await
        .unwrap();
    ws.send(Message::text(r#"{"t":"axis","id":"thr","v":0.5}"#))
        .await
        .unwrap();
    // state broadcast comes back to us too
    loop {
        let m = next_json(&mut ws).await;
        if m["t"] == "state" {
            assert_eq!(m["id"], "thr");
            break;
        }
    }
    assert_eq!(*rec.0.lock().unwrap(), vec!["b10+", "Z=0.50"]);

    // dropping the socket releases the held button
    drop(ws);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(rec.0.lock().unwrap().contains(&"b10-".to_string()));

    let status = server.status().await.unwrap();
    assert_eq!(status.clients, 0);
    server.shutdown().await;
}

#[tokio::test]
async fn new_device_waits_for_approval() {
    let mut cfg = Config::new(0, "testkey-testkey-1234".into());
    cfg.bind = "127.0.0.1:0".parse().unwrap();
    cfg.require_approval = true;
    let server = start(cfg, Box::new(Rec::default())).await.unwrap();
    let url = format!("ws://{}/ws", server.addr);
    let hello = r#"{"t":"hello","key":"testkey-testkey-1234","device":"ipad","token":"abcdef-0123456789xyz"}"#;

    // old panels without a token are told to update
    let (mut old, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    old.send(Message::text(
        r#"{"t":"hello","key":"testkey-testkey-1234","device":"x"}"#,
    ))
    .await
    .unwrap();
    assert_eq!(next_json(&mut old).await["msg"], "update panel");

    // denied
    let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    ws.send(Message::text(hello)).await.unwrap();
    assert_eq!(next_json(&mut ws).await["t"], "pending");
    assert_eq!(server.devices().pending.len(), 1);
    assert!(server.decide_device("abcdef", false));
    assert_eq!(next_json(&mut ws).await["msg"], "denied");

    // approved, then remembered
    let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    ws.send(Message::text(hello)).await.unwrap();
    assert_eq!(next_json(&mut ws).await["t"], "pending");
    server.decide_device("abcdef", true);
    assert_eq!(next_json(&mut ws).await["t"], "welcome");
    drop(ws);

    let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    ws.send(Message::text(hello)).await.unwrap();
    assert_eq!(next_json(&mut ws).await["t"], "welcome");

    // forgetting closes the live connection
    assert!(server.forget_device("abcdef"));
    assert_eq!(next_json(&mut ws).await["msg"], "denied");
}

#[tokio::test]
async fn editor_saves_and_activates() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = Config::new(0, "testkey-testkey-1234".into());
    cfg.bind = "127.0.0.1:0".parse().unwrap();
    cfg.require_approval = true;
    cfg.library = Some(vfd_server::library::Library::open(dir.path()).unwrap());
    let server = start(cfg, Box::new(Rec::default())).await.unwrap();

    // the host's editor URL carries a token that skips approval
    let url = server.editor_url();
    let token = url.split("&t=").nth(1).unwrap().to_string();
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.addr))
        .await
        .unwrap();
    let hello = serde_json::json!({"t":"hello","key":"testkey-testkey-1234","device":"editor","token":token});
    ws.send(Message::text(hello.to_string())).await.unwrap();
    let welcome = next_json(&mut ws).await;
    assert_eq!(welcome["t"], "welcome");

    let mut module = welcome["module"].clone();
    module["id"] = "Mine!".into();
    module["name"] = "Mine".into();
    let save = serde_json::json!({"t":"save_module","module":module,"activate":true});
    ws.send(Message::text(save.to_string())).await.unwrap();
    let mut swapped = false;
    let saved = loop {
        let m = next_json(&mut ws).await;
        if m["t"] == "module" {
            assert_eq!(m["module"]["id"], "mine");
            swapped = true;
        }
        if m["t"] == "saved" {
            break m;
        }
    };
    if !swapped {
        let m = next_json(&mut ws).await;
        assert_eq!(m["t"], "module", "panels get the new module in place");
    }
    assert_eq!(saved["id"], "mine");

    ws.send(Message::text(r#"{"t":"list_modules"}"#))
        .await
        .unwrap();
    let list = loop {
        let m = next_json(&mut ws).await;
        if m["t"] == "modules" {
            break m;
        }
    };
    assert_eq!(list["active"], "mine");
    assert_eq!(list["modules"].as_array().unwrap().len(), 2);

    // a broken module is refused with a reason
    let mut bad = module.clone();
    bad["pages"] = serde_json::json!([]);
    ws.send(Message::text(
        serde_json::json!({"t":"save_module","module":bad}).to_string(),
    ))
    .await
    .unwrap();
    let err = loop {
        let m = next_json(&mut ws).await;
        if m["t"] == "error" {
            break m;
        }
    };
    assert!(err["msg"].as_str().unwrap().contains("pages"), "{err}");
}

#[tokio::test]
async fn mock_telemetry_reaches_panels() {
    let mut cfg = Config::new(0, "testkey-testkey-1234".into());
    cfg.bind = "127.0.0.1:0".parse().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut t = vfd_telemetry::Config::from_env(dir.path().to_path_buf());
    t.mode = vfd_telemetry::Mode::Mock;
    cfg.telemetry = Some(t);
    let server = start(cfg, Box::new(Rec::default())).await.unwrap();
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", server.addr))
        .await
        .unwrap();
    ws.send(Message::text(r#"{"t":"hello","key":"testkey-testkey-1234","device":"test","token":"tok-0123456789abcdef"}"#))
        .await
        .unwrap();
    let welcome = next_json(&mut ws).await;
    assert_eq!(welcome["t"], "welcome");
    // the gear is in the welcome if the first frame came before we connected
    let mut seen_gear = welcome["signals"]["gear"].is_string();
    for _ in 0..20 {
        if seen_gear {
            break;
        }
        let m = next_json(&mut ws).await;
        if m["t"] == "signals" && m["values"]["gear"].is_string() {
            seen_gear = true;
            break;
        }
    }
    assert!(seen_gear, "gear signal never arrived");
    assert_eq!(server.telemetry_status().state, "mock");
}
