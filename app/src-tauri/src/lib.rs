use std::process::{Child, Command};
use std::sync::Mutex;
use tauri::{Manager, RunEvent};

struct ManagedChildren(Mutex<Vec<Child>>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // ── Resolve sidecar paths ────────────────────────────────────
            // In a packaged build these live in the resource dir as
            // "phosphor-server" and "phosphor-input" external binaries.
            // In dev we run them directly.
            let resource_dir = app.path().resource_dir().unwrap_or_default();

            let server_bin = resource_dir.join("binaries/phosphor-server");
            let input_bin  = resource_dir.join("binaries/phosphor-input");

            let mut children: Vec<Child> = Vec::new();

            // ── Launch Express server ────────────────────────────────────
            if server_bin.exists() {
                match Command::new(&server_bin).spawn() {
                    Ok(c) => { children.push(c); println!("[tauri] server started"); }
                    Err(e) => eprintln!("[tauri] server failed to start: {e}"),
                }
            } else {
                eprintln!("[tauri] server binary not found, expected packaged build");
            }

            // Input sidecar is managed by the server process; nothing to do here.
            let _ = input_bin;

            app.manage(ManagedChildren(Mutex::new(children)));

            // ── System tray ─────────────────────────────────────────────
            #[cfg(desktop)]
            {
                use tauri::menu::{MenuBuilder, MenuItem};
                use tauri::tray::TrayIconBuilder;

                let open_i  = MenuItem::with_id(app, "open",  "Open Panel",  true, None::<&str>)?;
                let editor_i= MenuItem::with_id(app, "editor","Layout Editor",true,None::<&str>)?;
                let quit_i  = MenuItem::with_id(app, "quit",  "Quit",        true, None::<&str>)?;
                let menu    = MenuBuilder::new(app).items(&[&open_i, &editor_i, &quit_i]).build()?;

                TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .menu(&menu)
                    .tooltip("Phosphor VFD — http://localhost:8443")
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "open"   => { let _ = open_url(app, "http://localhost:8443"); }
                        "editor" => { let _ = open_url(app, "http://localhost:8443/editor"); }
                        "quit"   => app.exit(0),
                        _ => {}
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .on_window_event(|_win, event| {
            // Keep running in tray when all windows are closed
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                // Kill managed server processes on exit
                if let Some(state) = app.try_state::<ManagedChildren>() {
                    let mut children = state.0.lock().unwrap();
                    for child in children.iter_mut() {
                        let _ = child.kill();
                    }
                }
            }
        });
}

#[cfg(desktop)]
fn open_url(app: &tauri::AppHandle, url: &str) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(url, None::<&str>)?;
    Ok(())
}
