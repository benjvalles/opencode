use std::{
    net::{TcpListener, TcpStream},
    process::Child,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    tray::TrayIconBuilder,
    Manager, RunEvent,
};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::UpdaterExt;

/// The local server this shell started, killed when the app exits.
struct Sidecar(Mutex<Option<Child>>);

fn free_port() -> Option<u16> {
    Some(TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port())
}

/// A fixed port for isolated runs, or any free one.
fn server_port() -> Option<u16> {
    if let Ok(port) = std::env::var("OPENCODE_SERVE_PORT") {
        return port.parse().ok();
    }
    free_port()
}

/// An ephemeral local password. It never leaves this machine: the server binds
/// loopback only and the UI receives it through the one-time auth token.
fn local_password() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    format!("{:x}{:x}", nanos, std::process::id())
}

/// The CLI that runs the local server: `OPENCODE_BIN` when set, the bundled
/// `codigoabierto` sidecar otherwise (with its target-triple name in a dev
/// build, where Tauri keeps it under `binaries/`).
fn binary() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("OPENCODE_BIN") {
        return path.into();
    }
    let exe = if cfg!(windows) { ".exe" } else { "" };
    if cfg!(debug_assertions) {
        return std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(format!("codigoabierto-server-{}{exe}", env!("TARGET_TRIPLE")));
    }
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(format!("codigoabierto-server{exe}"))))
        .unwrap_or_else(|| format!("codigoabierto-server{exe}").into())
}

/// The URL of a server already running on this machine, from the CLI's own
/// service discovery, with a one-time auth token for the Web UI.
fn existing_server(bin: &std::path::Path) -> Option<tauri::Url> {
    let status = std::process::Command::new(bin).args(["service", "status"]).output().ok()?;
    if !status.status.success() {
        return None;
    }
    let url = String::from_utf8_lossy(&status.stdout).trim().replace("0.0.0.0", "127.0.0.1");
    if url.is_empty() {
        return None;
    }
    let password = std::process::Command::new(bin).args(["service", "get", "password"]).output().ok()?;
    if !password.status.success() {
        return None;
    }
    let password = String::from_utf8_lossy(&password.stdout).trim().to_string();
    let token = STANDARD.encode(format!("opencode:{password}"));
    let target = tauri::Url::parse(&format!("{}/?auth_token={token}", url.trim_end_matches('/'))).ok()?;
    eprintln!("opencode-tauri: reusing server at {url}");
    Some(target)
}

/// Starts `opencode serve` on a free loopback port and returns the URL the
/// window should load, with the token the Web UI consumes once.
fn start_server(bin: &std::path::Path) -> Option<(tauri::Url, Child)> {
    let port = server_port()?;
    let password = local_password();
    let child = std::process::Command::new(bin)
        .args(["serve", "--port", &port.to_string()])
        .env("OPENCODE_PASSWORD", &password)
        .spawn()
        .ok()?;
    let token = STANDARD.encode(format!("opencode:{password}"));
    let target = tauri::Url::parse(&format!("http://127.0.0.1:{port}/?auth_token={token}")).ok()?;
    eprintln!("opencode-tauri: local server on port {port}");
    Some((target, child))
}

fn wait_until_listening(port: u16) {
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Routes `opencode://session/<id>` to that session in the window.
fn handle_deep_link(app: &tauri::AppHandle, url: &tauri::Url) {
    eprintln!("opencode-tauri: deep link {url}");
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.show();
    let _ = window.set_focus();
    if url.host_str() != Some("session") {
        return;
    }
    let id = url.path().trim_start_matches('/');
    if id.is_empty() {
        return;
    }
    let Ok(current) = window.url() else { return };
    let segments: Vec<&str> = current.path_segments().map(|segments| segments.collect()).unwrap_or_default();
    let Some(key) = segments.windows(2).find(|pair| pair[0] == "server").map(|pair| pair[1]) else {
        return;
    };
    let host = current.host_str().unwrap_or("127.0.0.1");
    let origin = match current.port() {
        Some(port) => format!("{}://{host}:{port}", current.scheme()),
        None => format!("{}://{host}", current.scheme()),
    };
    if let Ok(target) = tauri::Url::parse(&format!("{origin}/server/{key}/session/{id}")) {
        let _ = window.navigate(target);
    }
}

fn check_updates(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = match app.updater() {
            Ok(updater) => updater.check().await,
            Err(error) => {
                eprintln!("opencode-tauri: updater unavailable: {error}");
                return;
            }
        };
        match result {
            Ok(Some(update)) => eprintln!("opencode-tauri: update available: {}", update.version),
            Ok(None) => eprintln!("opencode-tauri: up to date"),
            Err(error) => eprintln!("opencode-tauri: update check failed: {error}"),
        }
    });
}

fn handle_menu(app: &tauri::AppHandle, id: &str) {
    match id {
        "quit" | "tray-quit" => app.exit(0),
        "update" => check_updates(app),
        "show" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        _ => {}
    }
}

fn setup_menu(app: &tauri::App) {
    let menu = (|| -> tauri::Result<()> {
        let update = MenuItemBuilder::with_id("update", "Check for updates…").build(app)?;
        let quit = MenuItemBuilder::with_id("quit", "Quit codigoabierto")
            .accelerator("CmdOrCtrl+Q")
            .build(app)?;
        let submenu = SubmenuBuilder::new(app, "codigoabierto")
            .item(&update)
            .separator()
            .item(&quit)
            .build()?;
        app.set_menu(MenuBuilder::new(app).item(&submenu).build()?)
            .map(|_| ())
    })();
    if let Err(error) = menu {
        eprintln!("opencode-tauri: app menu unavailable: {error}");
    }
    app.on_menu_event(|app, event| handle_menu(app, &event.id().0));

    let show = MenuItemBuilder::with_id("show", "Show OpenCode").build(app);
    let quit = MenuItemBuilder::with_id("tray-quit", "Quit").build(app);
    let (Ok(show), Ok(quit)) = (show, quit) else {
        eprintln!("opencode-tauri: tray menu unavailable");
        return;
    };
    let Ok(menu) = MenuBuilder::new(app).items(&[&show, &quit]).build() else {
        eprintln!("opencode-tauri: tray menu unavailable");
        return;
    };
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| handle_menu(app, &event.id().0));
    if let Some(icon) = app.default_window_icon().cloned() {
        tray = tray.icon(icon);
    }
    if let Err(error) = tray.build(app) {
        eprintln!("opencode-tauri: tray unavailable: {error}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            for arg in args {
                if let Ok(url) = tauri::Url::parse(arg.as_str()) {
                    if url.scheme() == "opencode" {
                        handle_deep_link(app, &url);
                    }
                }
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Sidecar(Mutex::new(None)));

    let builder = builder.setup(|app| {
        setup_menu(app);

        let handle = app.handle().clone();
        app.deep_link().on_open_url(move |event| {
            for url in event.urls() {
                handle_deep_link(&handle, &url);
            }
        });
        #[cfg(any(target_os = "linux", windows))]
        if let Err(error) = app.deep_link().register_all() {
            eprintln!("opencode-tauri: deep link registration failed: {error}");
        }

        // The Web UI still uses the Web Notification API; this proves the native path.
        if std::env::var("OPENCODE_NOTIFY_TEST").is_ok() {
            match app.notification().builder().title("OpenCode").body("Notification test").show() {
                Ok(()) => eprintln!("opencode-tauri: notification shown"),
                Err(error) => eprintln!("opencode-tauri: notification failed: {error}"),
            }
        }

        // Release builds check once at startup; OPENCODE_CHECK_UPDATES=1 forces it in dev.
        if !cfg!(debug_assertions) || std::env::var("OPENCODE_CHECK_UPDATES").is_ok() {
            check_updates(app.handle());
        }

        // In dev the window loads the Vite server and an already running backend, so
        // the sidecar only starts in a release build. OPENCODE_SIDECAR=1 forces it
        // in a debug build for testing.
        if !cfg!(debug_assertions) || std::env::var("OPENCODE_SIDECAR").is_ok() {
            let bin = binary();
            if std::env::var("OPENCODE_NO_REUSE").is_err() {
                if let Some(target) = existing_server(&bin) {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.navigate(target);
                    }
                    return Ok(());
                }
            }
            if let Some((target, child)) = start_server(&bin) {
                if let Some(port) = target.port() {
                    wait_until_listening(port);
                }
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.navigate(target);
                }
                *app.state::<Sidecar>().0.lock().expect("sidecar lock") = Some(child);
            }
        }
        Ok(())
    });

    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| {
        if matches!(event, RunEvent::Exit | RunEvent::ExitRequested { .. }) {
            if let Some(mut child) = app.state::<Sidecar>().0.lock().expect("sidecar lock").take() {
                eprintln!("opencode-tauri: stopping local server");
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    });
}
