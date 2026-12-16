// Wachsen Hoch as a desktop app: one window showing https://app.wachsenhoch.in, so every update to WH reaches the app at once.
// Pages on WH's own addresses open inside the window; any other link (a file's download link, a website in a comment) opens in
// the computer's browser. A second launch brings the open window to the front instead of opening another.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, Url, WebviewUrl, WebviewWindowBuilder};

const APP_URL: &str = "https://app.wachsenhoch.in/";

// Tells WH's pages they are inside the desktop app, so they stop offering "Get the app" (src/components/install-app-button.tsx).
fn mark_desktop_app() -> String {
    format!("window.__WH_DESKTOP__ = {{ version: '{}' }};", env!("CARGO_PKG_VERSION"))
}

fn stays_inside(url: &Url) -> bool {
    match url.scheme() {
        "https" => matches!(url.host_str(), Some("app.wachsenhoch.in") | Some("wachsenhoch.in") | Some("www.wachsenhoch.in")),
        "tauri" | "about" | "data" | "blob" => true,
        _ => false,
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let start: Url = APP_URL.parse().expect("app address");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(start))
                .title("Wachsen Hoch")
                .inner_size(1280.0, 820.0)
                .min_inner_size(380.0, 560.0)
                .initialization_script(&mark_desktop_app())
                .on_navigation(|url| {
                    if stays_inside(url) {
                        return true;
                    }
                    if matches!(url.scheme(), "https" | "http" | "mailto") {
                        let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
                    }
                    false
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Wachsen Hoch could not start");
}
