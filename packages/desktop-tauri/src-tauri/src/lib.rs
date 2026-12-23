use std::{
    net::{TcpListener, TcpStream},
    process::Child,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use tauri::{Manager, RunEvent};

/// The local server this shell started, killed when the app exits.
struct Sidecar(Mutex<Option<Child>>);

fn free_port() -> Option<u16> {
    Some(TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port())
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

/// Starts `opencode serve` on a free loopback port and returns the URL the
/// window should load, with the token the Web UI consumes once.
fn start_server() -> Option<(tauri::Url, Child)> {
    let port = free_port()?;
    let password = local_password();
    let bin = std::env::var("OPENCODE_BIN").unwrap_or_else(|_| "opencode".into());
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default().manage(Sidecar(Mutex::new(None)));

    // In dev the window loads the Vite server and an already running backend, so
    // the sidecar only starts in a release build. OPENCODE_SIDECAR=1 forces it
    // in a debug build for testing.
    if !cfg!(debug_assertions) || std::env::var("OPENCODE_SIDECAR").is_ok() {
        builder = builder.setup(|app| {
            if let Some((target, child)) = start_server() {
                if let Some(port) = target.port() {
                    wait_until_listening(port);
                }
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.navigate(target);
                }
                *app.state::<Sidecar>().0.lock().expect("sidecar lock") = Some(child);
            }
            Ok(())
        });
    }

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
