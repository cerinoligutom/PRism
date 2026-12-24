//! Keeps the window on PRism (issue #522). The page opens its links in the
//! browser itself, but some ways of following one never reach it, such as
//! "Open Link" in the webview's context menu. Without this, the other page
//! would load in PRism's place.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Url, Wry};

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("navigation")
        .on_navigation(|webview, url| {
            let dev_url = webview.config().build.dev_url.as_ref();
            let own = is_own_page(url, dev_url.filter(|_| tauri::is_dev()));
            if !own {
                open_outside(url);
            }
            own
        })
        .build()
}

/// Tauri serves PRism from `tauri://localhost` on macOS and Linux, and from
/// `http://tauri.localhost` on Windows. A dev build loads it from Vite.
fn is_own_page(url: &Url, dev_url: Option<&Url>) -> bool {
    match (url.scheme(), url.host_str()) {
        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost")) => true,
        _ => dev_url.is_some_and(|dev_url| dev_url.origin() == url.origin()),
    }
}

/// Hands a page to the browser, or an address to the mail app.
fn open_outside(url: &Url) {
    if !matches!(url.scheme(), "http" | "https" | "mailto") {
        return;
    }
    let url = url.to_string();
    // Off the main thread, like the opener plugin's own command. Tauri holds a
    // lock on its plugins until the webview has its answer.
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(err) = tauri_plugin_opener::open_url(&url, None::<&str>) {
            tracing::warn!(%err, "couldn't open a link outside PRism");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::is_own_page;
    use tauri::Url;

    fn own(page: &str, dev_url: Option<&str>) -> bool {
        let parse = |url: &str| Url::parse(url).unwrap();
        is_own_page(&parse(page), dev_url.map(parse).as_ref())
    }

    #[test]
    fn prism_loads_in_the_window_on_every_platform() {
        for page in [
            "tauri://localhost/",
            "tauri://localhost/dashboard/authored?tab=reviews#top",
            "http://tauri.localhost/",
            "https://tauri.localhost/settings",
        ] {
            assert!(own(page, None), "{page}");
        }
    }

    #[test]
    fn nothing_else_loads_in_the_window() {
        for page in [
            "https://github.com/acme/storefront/pull/7",
            "http://localhost:5173/",
            "https://tauri.localhost.example.com/",
            "tauri://example.com/",
            "mailto:ada@example.com",
            "file:///etc/hosts",
            "about:blank",
        ] {
            assert!(!own(page, None), "{page}");
        }
    }

    #[test]
    fn a_dev_build_also_loads_its_dev_server() {
        let dev_url = Some("http://localhost:5173");
        assert!(own("http://localhost:5173/dashboard/authored", dev_url));
        for page in ["http://localhost:5174/", "https://localhost:5173/"] {
            assert!(!own(page, dev_url), "{page}");
        }
    }
}
