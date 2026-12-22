use std::net::TcpListener;
#[cfg(all(unix, not(feature = "mas")))]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn is_mas_build() -> bool {
    cfg!(feature = "mas") || std::env::var("AIPULSE_MAS").as_deref() == Ok("1")
}

/// Holds the spawned Python backend so it can be killed when the app exits.
struct BackendProcess(Mutex<Option<Child>>);

/// The port selected for this app instance's local backend. It is exposed to
/// every webview through `get_backend_url`, so the main dashboard and any
/// popped-out widget always connect to the same backend.
struct BackendPort(u16);

const PREFERRED_BACKEND_PORT: u16 = 8000;

fn choose_backend_port() -> u16 {
    // Keep the old port when it is available, so existing local integrations
    // keep working. If another local service owns it, ask the OS for a free
    // ephemeral port instead of making the app go offline.
    if TcpListener::bind(("0.0.0.0", PREFERRED_BACKEND_PORT)).is_ok() {
        return PREFERRED_BACKEND_PORT;
    }

    TcpListener::bind(("0.0.0.0", 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .unwrap_or(PREFERRED_BACKEND_PORT)
}

#[tauri::command]
fn get_backend_url(state: tauri::State<'_, BackendPort>) -> String {
    format!("http://127.0.0.1:{}", state.0)
}

/// Open System Settings straight to Privacy & Security › Full Disk Access.
/// Recent macOS puts Chrome's cookie DB behind that permission, so the Claude
/// reader needs it; the orb shows a "GRANT ACCESS" prompt that lands here.
/// (Uses `open` rather than the opener plugin: the x-apple.systempreferences
/// scheme isn't in the plugin's URL scope.)
#[tauri::command]
fn open_full_disk_access_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if is_mas_build() {
            return Ok(());
        }
        return Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to open System Settings: {e}"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(())
    }
}

/// Kill the backend and ALL its descendants. The bundled backend is a
/// PyInstaller one-file binary: a bootloader process that spawns the real
/// server as a child. Killing just our direct child (the bootloader) can orphan
/// the server and leave its local port bound for the next launch. We spawn the
/// backend in its own process group (pgid = its pid) so one group-kill takes
/// out the whole tree.
fn kill_backend(state: &BackendProcess) {
    if let Ok(mut guard) = state.0.lock() {
        if let Some(child) = guard.as_mut() {
            #[cfg(unix)]
            if !is_mas_build() {
                let pid = child.id();
                // Negative pid = kill the entire process group.
                let _ = Command::new("kill")
                    .args(["-9", &format!("-{pid}")])
                    .status();
            }
            #[cfg(windows)]
            {
                let pid = child.id();
                let _ = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            let _ = child.kill(); // fallback + reaps the direct child
            let _ = child.wait();
        }
        *guard = None;
    }
}

/// Launch the desktop app for a given provider orb (double-click on a widget).
/// Whitelisted to the four known providers so the frontend can't ask us to open
/// arbitrary applications.
#[tauri::command]
fn open_provider_app(provider: String) -> Result<(), String> {
    if is_mas_build() {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let app = match provider.as_str() {
            "claude" => "Claude",
            "codex" => "Codex",
            "antigravity" => "Antigravity",
            "grok" => "Grok Bot",
            other => return Err(format!("unknown provider: {other}")),
        };
        return Command::new("open")
            .arg("-a")
            .arg(app)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to open {app}: {e}"));
    }
    #[cfg(target_os = "windows")]
    {
        let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let target: String = match provider.as_str() {
            "antigravity" => {
                let exe = format!("{local_app}\\Programs\\Antigravity\\Antigravity.exe");
                if Path::new(&exe).exists() { exe } else { "https://antigravity.google".into() }
            }
            "grok" => {
                let exe = format!("{local_app}\\Programs\\Grok Bot\\Grok Bot.exe");
                if Path::new(&exe).exists() { exe } else { "https://grok.com".into() }
            }
            "claude" => {
                let exe = format!("{local_app}\\AnthropicClaude\\claude.exe");
                if Path::new(&exe).exists() { exe } else { "https://claude.ai".into() }
            }
            "codex" => "https://chatgpt.com".into(),
            other => return Err(format!("unknown provider: {other}")),
        };
        return Command::new("cmd")
            .args(["/C", "start", "", &target])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to open {provider}: {e}"));
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = provider;
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
fn secure_store_path() -> std::path::PathBuf {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".into());
    Path::new(&base).join("AIUsageBall").join("secure_store.json")
}

/// Read a value from the macOS Keychain (service "AIUsageBall") or local app store on Windows/Linux.
#[tauri::command]
fn secure_get(key: String) -> Option<String> {
    if is_mas_build() {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("security")
            .args(["find-generic-password", "-s", "AIUsageBall", "-a", &key, "-w"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
        return if s.is_empty() { None } else { Some(s) };
    }
    #[cfg(not(target_os = "macos"))]
    {
        let path = secure_store_path();
        let raw = std::fs::read_to_string(path).ok()?;
        let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&raw).ok()?;
        let val = map.get(&key)?.as_str()?.trim().to_string();
        if val.is_empty() { None } else { Some(val) }
    }
}

/// Write a value to the macOS Keychain (service "AIUsageBall") or local app store on Windows/Linux.
#[tauri::command]
fn secure_set(key: String, value: String) -> Result<(), String> {
    if is_mas_build() {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("security")
            .args(["add-generic-password", "-U", "-s", "AIUsageBall", "-a", &key, "-w", &value])
            .status()
            .map_err(|e| e.to_string())?;
        return if status.success() { Ok(()) } else { Err("keychain write failed".into()) };
    }
    #[cfg(not(target_os = "macos"))]
    {
        let path = secure_store_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut map: serde_json::Map<String, serde_json::Value> = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        map.insert(key, serde_json::Value::String(value));
        let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }
}

/// Start the FastAPI backend on the port selected for this app instance.
///
/// Order of preference:
///  1. The self-contained sidecar bundled as an app **resource**
///     (Contents/Resources/aipulse-server/aipulse-server) — this is what ships
///     to end users. It's a PyInstaller **onedir** build, not onefile: the
///     whole Python backend is frozen into a folder that's already unpacked
///     at build time. A onefile build has to re-extract itself (~50MB) to a
///     fresh temp dir on EVERY launch — measured ~10-13s per launch, every
///     single time. onedir needs no extraction: measured ~2s standalone.
///  2. A venv + server.py under ~/Library/Application Support (dev machines
///     that set this up), overridable via AIPULSE_PYTHON / AIPULSE_SERVER.
///  3. The repo's server/venv (running from a source checkout).
fn spawn_backend(app: &tauri::App, port: u16) -> Option<Child> {
    let mas = is_mas_build();
    // Sweep up any backend left over from a previous run (crash, or an older
    // version that didn't group-kill). Skipped in sandboxed MAS builds.
    #[cfg(unix)]
    if !mas {
        let _ = Command::new("pkill")
            .args(["-f", "Contents/Resources/backend/aipulse-server"])
            .status();
    }

    let quiet = |mut cmd: Command| {
        // Discard stdout/stderr — an inherited, unread pipe can fill up and
        // stall the server before it finishes binding the port.
        // process_group(0): run the backend in its own process group (pgid =
        // child pid) so kill_backend can take out the whole tree with one
        // group-kill (the server may itself spawn helper subprocesses).
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(all(unix, not(feature = "mas")))]
        if !mas {
            cmd.process_group(0);
        }
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.spawn()
    };

    // 1) Bundled sidecar resource: backend/aipulse-server(.exe).
    if let Ok(resource_dir) = app.path().resource_dir() {
        let exe_name = if cfg!(windows) { "aipulse-server.exe" } else { "aipulse-server" };
        let sidecar = resource_dir.join("backend").join(exe_name);
        if sidecar.exists() {
            let mut cmd = Command::new(&sidecar);
            cmd.env("AIPULSE_PORT", port.to_string());
            if mas {
                cmd.env("AIPULSE_MAS", "1");
            }
            match quiet(cmd) {
                Ok(child) => {
                    println!("Started bundled AI Usage Ball backend (pid {})", child.id());
                    return Some(child);
                }
                Err(e) => eprintln!("Failed to start bundled backend: {e}"),
            }
        }
    }

    // 2 & 3) Fall back to a Python venv + server.py (development machines).
    let manifest_dir = env!("CARGO_MANIFEST_DIR"); // .../dashboard/src-tauri
    let (app_support_python, app_support_server, repo_python, repo_server) = if cfg!(windows) {
        let app_data = std::env::var("APPDATA").unwrap_or_default();
        let app_support = format!("{app_data}\\AIPulse");
        (
            format!("{app_support}\\venv\\Scripts\\python.exe"),
            format!("{app_support}\\server.py"),
            format!("{manifest_dir}\\..\\..\\server\\venv\\Scripts\\python.exe"),
            format!("{manifest_dir}\\..\\..\\server\\server.py"),
        )
    } else {
        let home = std::env::var("HOME").unwrap_or_default();
        let app_support = format!("{home}/Library/Application Support/AIPulse");
        (
            format!("{app_support}/venv/bin/python"),
            format!("{app_support}/server.py"),
            format!("{manifest_dir}/../../server/venv/bin/python"),
            format!("{manifest_dir}/../../server/server.py"),
        )
    };

    let pick = |override_var: &str, app_support_path: String, repo_path: String| {
        std::env::var(override_var).unwrap_or_else(|_| {
            if Path::new(&app_support_path).exists() { app_support_path } else { repo_path }
        })
    };
    let python = pick("AIPULSE_PYTHON", app_support_python, repo_python);
    let server = pick("AIPULSE_SERVER", app_support_server, repo_server);

    if !Path::new(&python).exists() || !Path::new(&server).exists() {
        eprintln!(
            "AI Usage Ball backend not found (no bundled sidecar, python={python}, \
             server={server}); skipping auto-start."
        );
        return None;
    }

    let mut cmd = Command::new(&python);
    cmd.arg(&server).env("AIPULSE_PORT", port.to_string());
    if mas {
        cmd.env("AIPULSE_MAS", "1");
    }
    match quiet(cmd) {
        Ok(child) => {
            println!("Started AI Usage Ball backend from venv (pid {})", child.id());
            Some(child)
        }
        Err(e) => {
            eprintln!("Failed to start AI Usage Ball backend: {e}");
            None
        }
    }
}

/// Poll the OS-global cursor position and, for any popped-out widget window
/// the cursor sits over continuously for DWELL_MS, emit "hover-dwell-start"/
/// "hover-dwell-end" to that window so the frontend can drive the liquid the
/// same way it would from a native `mouseenter`/`mouseleave`.
///
/// WHY: widgets are `alwaysOnBottom` + `focus: false`, so they're permanently
/// an "inactive" window to Cocoa. WKWebView deliberately withholds DOM
/// mouseenter/mousemove/mouseleave from inactive windows (see WebKit bug
/// 187545 — filed to STOP background windows from receiving hover, i.e. this
/// is intentional WebKit policy, not a missing config flag). `CGEvent`'s
/// global cursor location is a plain OS query, not a delivered window event,
/// so it isn't gated by window activation at all — this sidesteps the
/// suppression entirely instead of fighting it.
#[cfg(target_os = "macos")]
fn spawn_widget_hover_poller(app: tauri::AppHandle) {
    use core_graphics::event::CGEvent;
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    const DWELL: Duration = Duration::from_millis(2000);
    const POLL_INTERVAL: Duration = Duration::from_millis(120);
    const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(1000);

    std::thread::spawn(move || {
        // label -> (entered_at, dwell_fired)
        let mut state: HashMap<String, (Instant, bool)> = HashMap::new();
        loop {
            let widgets: Vec<(String, tauri::WebviewWindow)> = app
                .webview_windows()
                .into_iter()
                .filter(|(label, _)| label.starts_with("widget-"))
                .collect();

            if widgets.is_empty() {
                state.clear();
                std::thread::sleep(IDLE_POLL_INTERVAL);
                continue;
            }

            std::thread::sleep(POLL_INTERVAL);

            let Ok(source) = CGEventSource::new(CGEventSourceStateID::CombinedSessionState) else { continue };
            let Ok(event) = CGEvent::new(source) else { continue };
            let cursor = event.location(); // top-left origin in logical points

            let active_labels: std::collections::HashSet<String> =
                widgets.iter().map(|(l, _)| l.clone()).collect();
            state.retain(|label, _| active_labels.contains(label));

            for (label, window) in widgets {
                let (Ok(pos), Ok(size), Ok(scale)) = (
                    window.outer_position(),
                    window.outer_size(),
                    window.scale_factor(),
                ) else { continue };
                let scale = if scale > 0.0 { scale } else { 1.0 };
                let x0 = pos.x as f64 / scale;
                let y0 = pos.y as f64 / scale;
                let x1 = x0 + size.width as f64 / scale;
                let y1 = y0 + size.height as f64 / scale;
                let inside = cursor.x >= x0 && cursor.x <= x1 && cursor.y >= y0 && cursor.y <= y1;

                let entry = state.entry(label.clone());
                match (inside, entry) {
                    (true, std::collections::hash_map::Entry::Vacant(v)) => {
                        v.insert((Instant::now(), false));
                    }
                    (true, std::collections::hash_map::Entry::Occupied(mut o)) => {
                        let (entered_at, fired) = *o.get();
                        if !fired && entered_at.elapsed() >= DWELL {
                            // emit() broadcasts to every window by default — must scope
                            // to this widget's own label, or hovering one widget wrongly
                            // starts the liquid flowing on all of them.
                            let _ = window.emit_to(label.as_str(), "hover-dwell-start", ());
                            o.insert((entered_at, true));
                        }
                    }
                    (false, std::collections::hash_map::Entry::Occupied(o)) => {
                        let (_, fired) = *o.get();
                        if fired {
                            let _ = window.emit_to(label.as_str(), "hover-dwell-end", ());
                        }
                        o.remove();
                    }
                    (false, std::collections::hash_map::Entry::Vacant(_)) => {}
                }
            }
        }
    });
}

#[cfg(target_os = "windows")]
fn spawn_widget_hover_poller(app: tauri::AppHandle) {
    use std::collections::HashMap;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    const DWELL: Duration = Duration::from_millis(2000);
    const POLL_INTERVAL: Duration = Duration::from_millis(120);
    const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(1000);

    std::thread::spawn(move || {
        let mut state: HashMap<String, (Instant, bool)> = HashMap::new();
        loop {
            let widgets: Vec<(String, tauri::WebviewWindow)> = app
                .webview_windows()
                .into_iter()
                .filter(|(label, _)| label.starts_with("widget-"))
                .collect();

            if widgets.is_empty() {
                state.clear();
                std::thread::sleep(IDLE_POLL_INTERVAL);
                continue;
            }

            std::thread::sleep(POLL_INTERVAL);

            let mut pt = POINT { x: 0, y: 0 };
            let ok = unsafe { GetCursorPos(&mut pt) } != 0;
            if !ok {
                continue;
            }

            let active_labels: std::collections::HashSet<String> =
                widgets.iter().map(|(l, _)| l.clone()).collect();
            state.retain(|label, _| active_labels.contains(label));

            for (label, window) in widgets {
                let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) else {
                    continue;
                };
                let x0 = pos.x;
                let y0 = pos.y;
                let x1 = x0 + size.width as i32;
                let y1 = y0 + size.height as i32;
                let inside = pt.x >= x0 && pt.x <= x1 && pt.y >= y0 && pt.y <= y1;

                let entry = state.entry(label.clone());
                match (inside, entry) {
                    (true, std::collections::hash_map::Entry::Vacant(v)) => {
                        v.insert((Instant::now(), false));
                    }
                    (true, std::collections::hash_map::Entry::Occupied(mut o)) => {
                        let (entered_at, fired) = *o.get();
                        if !fired && entered_at.elapsed() >= DWELL {
                            let _ = window.emit_to(label.as_str(), "hover-dwell-start", ());
                            o.insert((entered_at, true));
                        }
                    }
                    (false, std::collections::hash_map::Entry::Occupied(o)) => {
                        let (_, fired) = *o.get();
                        if fired {
                            let _ = window.emit_to(label.as_str(), "hover-dwell-end", ());
                        }
                        o.remove();
                    }
                    (false, std::collections::hash_map::Entry::Vacant(_)) => {}
                }
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init());
    #[cfg(not(feature = "mas"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let backend_port = choose_backend_port();
            let backend = spawn_backend(app, backend_port);
            app.manage(BackendPort(backend_port));
            app.manage(BackendProcess(Mutex::new(backend)));
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            spawn_widget_hover_poller(app.handle().clone());

            #[cfg(target_os = "windows")]
            {
                use tauri::menu::{Menu, MenuItem};
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
                let open_item = MenuItem::with_id(app, "open", "Open Dashboard", true, None::<&str>)?;
                let quit_item = MenuItem::with_id(app, "quit", "Quit AI Usage Ball", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&open_item, &quit_item])?;
                let mut tray_builder = TrayIconBuilder::new()
                    .menu(&menu)
                    .tooltip("AI Usage Ball")
                    .show_menu_on_left_click(false)
                    .on_menu_event(|app_handle, event| match event.id.as_ref() {
                        "open" => {
                            if let Some(window) = app_handle.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
                            if let Some(state) = app_handle.try_state::<BackendProcess>() {
                                kill_backend(&state);
                            }
                            for (_, win) in app_handle.webview_windows() {
                                let _ = win.close();
                            }
                            app_handle.exit(0);
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            let app_handle = tray.app_handle();
                            if let Some(window) = app_handle.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                            }
                        }
                    });
                if let Some(icon) = app.default_window_icon() {
                    tray_builder = tray_builder.icon(icon.clone());
                }
                tray_builder.build(app)?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![open_provider_app, secure_get, secure_set, get_backend_url, open_full_disk_access_settings])
        .on_window_event(|window, event| {
            // Closing the main window only HIDES it (so a desktop widget / tray icon
            // can bring it back via show()), rather than destroying it.
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // Tear down the backend (whole process group) so it doesn't outlive
            // the app. Handle BOTH exit events: in practice quitting via the
            // Apple quit event only reliably delivers RunEvent::Exit here, and
            // relying on ExitRequested alone left zombie backends holding
            // the dynamically selected backend port.
            match event {
                #[cfg(target_os = "macos")]
                tauri::RunEvent::Reopen { has_visible_windows, .. } => {
                    if !has_visible_windows {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                }
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit => {
                    if let Some(state) = app_handle.try_state::<BackendProcess>() {
                        kill_backend(&state);
                    }
                }
                _ => {}
            }
        });
}
