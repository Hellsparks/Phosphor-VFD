//! Tauri host: runs the server in-process, shows pairing links and status,
//! and lives in the tray while you play.

use std::path::PathBuf;

use tauri::menu::{MenuBuilder, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_opener::OpenerExt;
use vfd_server::devices::DeviceList;
use vfd_server::library::{Library, ModuleInfo};
use vfd_server::{net::Links, Config, Monitor, ServerHandle, Status, TestCmd, DEFAULT_PORT};

struct Host {
    server: ServerHandle,
    library: Library,
}

/// `~/.config/phosphor-vfd` or `%APPDATA%\\phosphor-vfd`, shared with `vfd-headless`
/// so both use the same access key, modules and approved devices.
fn config_dir(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().config_dir()?.join("phosphor-vfd"))
}

/// Earlier builds kept their files in the Tauri app folder. Copy anything the
/// shared folder does not have yet, so saved modules and approvals survive.
fn migrate_old_dir(app: &AppHandle, dir: &std::path::Path) {
    let Ok(old) = app.path().app_config_dir() else {
        return;
    };
    if old == dir || !old.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(dir.join("modules"));
    for name in ["access-key", "devices.json", "active-module", "open-mode"] {
        let (from, to) = (old.join(name), dir.join(name));
        if from.exists() && !to.exists() {
            let _ = std::fs::copy(from, to);
        }
    }
    if let Ok(entries) = std::fs::read_dir(old.join("modules")) {
        for e in entries.flatten() {
            let to = dir.join("modules").join(e.file_name());
            if !to.exists() {
                let _ = std::fs::copy(e.path(), to);
            }
        }
    }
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
    host.server
        .status()
        .await
        .ok_or_else(|| "server stopped".into())
}

#[tauri::command]
fn telemetry(host: State<'_, Host>) -> vfd_telemetry::Status {
    host.server.telemetry_status()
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

/// Fire one output from the TEST page (optionally after a delay for binding).
#[tauri::command]
async fn test_output(host: State<'_, Host>, cmd: TestCmd) -> Result<(), String> {
    host.server.test(cmd).await;
    Ok(())
}

#[tauri::command]
async fn monitor(host: State<'_, Host>) -> Result<Monitor, String> {
    host.server
        .monitor()
        .await
        .ok_or_else(|| "server stopped".into())
}

#[tauri::command]
fn key_names() -> Vec<&'static str> {
    vfd_core::keys::KEYS.iter().map(|k| k.name).collect()
}

#[tauri::command]
fn platform() -> &'static str {
    std::env::consts::OS
}

#[derive(serde::Serialize)]
struct Modules {
    active: String,
    modules: Vec<ModuleInfo>,
}

#[tauri::command]
fn modules(host: State<'_, Host>) -> Modules {
    Modules {
        active: host.library.active_id(),
        modules: host.library.list(),
    }
}

/// Import a module file picked in the host window (bytes from a file input).
#[tauri::command]
fn import_module(host: State<'_, Host>, bytes: Vec<u8>) -> Result<ModuleInfo, String> {
    host.library.import(&bytes).map_err(|e| e.to_string())
}

#[tauri::command]
async fn activate_module(host: State<'_, Host>, id: String) -> Result<(), String> {
    let m = host.library.set_active(&id).map_err(|e| e.to_string())?;
    host.server.load_module(m).await;
    Ok(())
}

#[tauri::command]
async fn delete_module(host: State<'_, Host>, id: String) -> Result<(), String> {
    let was_active = host.library.active_id() == id;
    host.library.delete(&id).map_err(|e| e.to_string())?;
    if was_active {
        host.server.load_module(host.library.active()).await;
    }
    Ok(())
}

/// Write the module as JSON into the Downloads folder and return the path.
#[tauri::command]
fn export_module(app: AppHandle, host: State<'_, Host>, id: String) -> Result<String, String> {
    let text = host.library.export(&id).map_err(|e| e.to_string())?;
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.vfd.json", vfd_server::library::safe_id(&id)));
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

/// URL of the layout editor, pre-approved for this run.
#[tauri::command]
fn editor_url(host: State<'_, Host>) -> String {
    host.server.editor_url()
}

#[tauri::command]
fn devices(host: State<'_, Host>) -> DeviceList {
    host.server.devices()
}

#[tauri::command]
fn decide_device(host: State<'_, Host>, id: String, approve: bool) -> bool {
    host.server.decide_device(&id, approve)
}

#[tauri::command]
fn forget_device(host: State<'_, Host>, id: String) -> bool {
    host.server.forget_device(&id)
}

/// Turning approval off is remembered in `<config>/open-mode`.
#[tauri::command]
fn set_require_approval(app: AppHandle, host: State<'_, Host>, on: bool) -> Result<(), String> {
    let flag = config_dir(&app)
        .map_err(|e| e.to_string())?
        .join("open-mode");
    if on {
        let _ = std::fs::remove_file(flag);
    } else {
        std::fs::write(flag, "approval off\n").map_err(|e| e.to_string())?;
    }
    host.server.set_require_approval(on);
    Ok(())
}

#[tauri::command]
fn local_url(host: State<'_, Host>) -> String {
    format!(
        "http://localhost:{}/?k={}",
        host.server.addr.port(),
        host.server.access_key
    )
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("only http(s) links".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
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
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app)
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            status,
            telemetry,
            links,
            qr_svg,
            enable_tailscale_https,
            open_url,
            local_url,
            test_output,
            monitor,
            key_names,
            platform,
            modules,
            import_module,
            activate_module,
            delete_module,
            export_module,
            devices,
            decide_device,
            forget_device,
            set_require_approval,
            editor_url
        ])
        .setup(|app| {
            let dir = config_dir(app.handle())?;
            migrate_old_dir(app.handle(), &dir);
            let key = load_or_create_key(&dir);
            let port = std::env::var("VFD_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(DEFAULT_PORT);
            let out = if std::env::var_os("VFD_DRY_RUN").is_some() {
                Box::new(vfd_output::LogSink::default()) as Box<dyn vfd_output::OutputSink>
            } else {
                vfd_output::open_default()
            };
            let library = Library::open(&dir)?;
            let mut config = Config::new(port, key);
            config.module = library.active();
            config.require_approval = !dir.join("open-mode").exists();
            config.devices_file = Some(dir.join("devices.json"));
            config.telemetry = Some(vfd_telemetry::Config::from_env(dir.join("sc-schema")));
            config.library = Some(Library::open(&dir)?);
            let server = tauri::async_runtime::block_on(vfd_server::start(config, out))?;

            // Bring the window up when a new device asks to be approved.
            let mut pending = server.watch_pending();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while pending.changed().await.is_ok() {
                    if *pending.borrow() > 0 {
                        show_main(&handle);
                    }
                }
            });
            app.manage(Host { server, library });

            let open = MenuItem::with_id(app, "open", "Show host window", true, None::<&str>)?;
            let panel =
                MenuItem::with_id(app, "panel", "Open panel on this PC", true, None::<&str>)?;
            let quit = MenuItem::with_id(
                app,
                "quit",
                "Quit (releases all outputs)",
                true,
                None::<&str>,
            )?;
            let menu = MenuBuilder::new(app)
                .items(&[&open, &panel, &quit])
                .build()?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().expect("bundle icon").clone())
                .tooltip("Phosphor VFD")
                .menu(&menu)
                .on_menu_event(|app, ev| match ev.id.as_ref() {
                    "open" => show_main(app),
                    "panel" => {
                        let h = app.state::<Host>();
                        let url = format!(
                            "http://localhost:{}/?k={}",
                            h.server.addr.port(),
                            h.server.access_key
                        );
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
