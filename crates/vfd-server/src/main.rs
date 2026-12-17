//! `vfd-headless`: the host server without a window. Handy on a second PC,
//! for development, and for checking a panel without the Tauri app.
//!
//! ```text
//! vfd-headless [--port 7766] [--module path.json] [--dry-run]
//! ```

use std::path::PathBuf;

use vfd_core::Module;
use vfd_server::{Config, DEFAULT_PORT};

fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("phosphor-vfd")
}

/// Reuse the key across restarts so paired phones keep working.
fn load_or_create_key() -> String {
    let path = config_dir().join("access-key");
    if let Ok(k) = std::fs::read_to_string(&path) {
        let k = k.trim().to_string();
        if k.len() >= 16 {
            return k;
        }
    }
    let k = vfd_server::new_access_key();
    let _ = std::fs::create_dir_all(config_dir());
    let _ = std::fs::write(&path, &k);
    k
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut port = DEFAULT_PORT;
    let mut module_path: Option<PathBuf> = None;
    let mut dry_run = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|p| p.parse().ok()).expect("--port N"),
            "--module" => module_path = args.next().map(PathBuf::from),
            "--dry-run" => dry_run = true,
            "-h" | "--help" => {
                println!("vfd-headless [--port {DEFAULT_PORT}] [--module file.json] [--dry-run]");
                return;
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }

    let mut config = Config::new(port, load_or_create_key());
    config.telemetry = Some(vfd_telemetry::Config::from_env(
        config_dir().join("sc-schema"),
    ));
    match vfd_server::library::Library::open(&config_dir()) {
        Ok(lib) => {
            config.module = lib.active();
            config.library = Some(lib);
        }
        Err(e) => eprintln!("module library unavailable: {e}"),
    }
    if let Some(p) = module_path {
        let text = std::fs::read_to_string(&p).expect("read module");
        config.module = Module::from_json(&text).unwrap_or_else(|e| {
            eprintln!("{}: {e}", p.display());
            std::process::exit(1);
        });
    }
    let out: Box<dyn vfd_output::OutputSink> = if dry_run {
        Box::new(vfd_output::LogSink::default())
    } else {
        vfd_output::open_default()
    };

    let server = vfd_server::start(config, out).await.expect("bind");
    let links = server.links();
    println!("Phosphor VFD on port {}", server.addr.port());
    if let Some(l) = &links.lan {
        println!("  LAN:        {l}");
    }
    if let Some(l) = &links.tailscale_https {
        println!("  Tailscale:  {l}");
        if let Some(c) = &links.serve_command {
            println!("              (run `{c}` once to enable HTTPS)");
        }
    }
    println!(
        "  This PC:    http://localhost:{}/?k={}",
        server.addr.port(),
        server.access_key
    );
    println!("  Editor:     {}", server.editor_url());
    println!(
        "  Game link:  VFD_TELEMETRY=off|mock to change, see the wiki (Star-Citizen-Feedback)"
    );

    let _ = tokio::signal::ctrl_c().await;
    println!("releasing outputs ...");
    server.shutdown().await;
}
