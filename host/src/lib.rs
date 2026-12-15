//! Tauri host: runs the server in-process, shows pairing links and status,
//! and lives in the tray while you play.

use std::path::PathBuf;

use tauri::menu::{MenuBuilder, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_opener::OpenerExt;
use vfd_server::{net::Links, Config, ServerHandle, Status, DEFAULT_PORT};

struct Host {
    server: ServerHandle,
}

fn load_or_create_key(dir: &PathBuf) -> String {
    let path = dir.join("access-key");
    if let Ok(k) = std::fs::read_to_string(&path) {
        let k = k.trim().to_string();
        if k.len() >= 16 {
            return k;
        }
    }
    let k = vfd_server::new_access_key();
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(&path, &k);
    k
}

#[tauri::command]
async fn status(host: State<'_, Host>) -> Result<Status, String> {
    host.server.status().await.ok_or_else(|| "server stopped".into())
}

#[tauri::command]
async fn links(host: State<'_, Host>) -> Result<Links, String> {
    let server = host.server.clone();
    // Calls the tailscale CLI, keep it off the UI thread.
    tauri::async_runtime::spawn_blocking(move || server.links())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn qr_svg(text: String) -> Result<String, String> {
    use qrcode::render::svg;
    let code = qrcode::QrCode::new(text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code
        .render::<svg::Color<'_>>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .dark_color(svg::Color("#4fe3c1"))
        .light_color(svg::Color("#040706"))
        .build())
}

/// Runs `tailscale serve --bg <port>` so phones get a real HTTPS certificate.
/// Only called when the user presses the button in the host window.
#[tauri::command]
async fn enable_tailscale_https(host: State<'_, Host>) -> Result<String, String> {
    let port = host.server.addr.port().to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let out = std::process::Command::new("tailscale")
            .args(["serve", "--bg", &port])
            .output()
            .map_err(|e| format!("could not run tailscale: {e}"))?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if out.status.success() {
            Ok(text)
        } else {
            Err(text)
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn local_url(host: State<'_, Host>) -> String {
    format!("http://localhost:{}/?k={}", host.server.addr.port(), host.server.access_key)
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("only http(s) links".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            status,
            links,
            qr_svg,
            enable_tailscale_https,
            open_url,
            local_url
        ])
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let key = load_or_create_key(&dir);
            let port = std::env::var("VFD_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
            let out = if std::env::var_os("VFD_DRY_RUN").is_some() {
                Box::new(vfd_output::LogSink::default()) as Box<dyn vfd_output::OutputSink>
            } else {
                vfd_output::open_default()
            };
            let server = tauri::async_runtime::block_on(vfd_server::start(Config::new(port, key), out))?;
            app.manage(Host { server });

            let open = MenuItem::with_id(app, "open", "Show host window", true, None::<&str>)?;
            let panel = MenuItem::with_id(app, "panel", "Open panel on this PC", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit (releases all outputs)", true, None::<&str>)?;
            let menu = MenuBuilder::new(app).items(&[&open, &panel, &quit]).build()?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().expect("bundle icon").clone())
                .tooltip("Phosphor VFD")
                .menu(&menu)
                .on_menu_event(|app, ev| match ev.id.as_ref() {
                    "open" => show_main(app),
                    "panel" => {
                        let h = app.state::<Host>();
                        let url = format!("http://localhost:{}/?k={}", h.server.addr.port(), h.server.access_key);
                        let _ = app.opener().open_url(url, None::<&str>);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps the server running in the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to build Phosphor VFD");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            let server = app.state::<Host>().server.clone();
            tauri::async_runtime::block_on(server.shutdown());
        }
    });
}
