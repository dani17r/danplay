//! La ventana de YouTube: la persona entra con su cuenta y sus cookies de
//! YouTube quedan para yt-dlp. Sin ellas, tras unas cuantas descargas
//! seguidas YouTube contesta «confirma que no eres un robot» y no deja bajar
//! nada más durante un rato (ver `library::ytsession`).
//!
//! Es una página de fuera (youtube.com) en una ventana sin permisos: no habla
//! con la app. La app la vigila desde aquí: en cuanto ve la sesión iniciada
//! en YouTube, guarda las cookies y la cierra sola; si la persona la cierra
//! antes, las guarda si ya había entrado. Cada vez avisa a la interfaz
//! (`EVENT`) con cómo quedó la sesión.
use crate::core::Core;
use server::services::ytsession as ys;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::webview::Cookie;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "youtube";
/// Cómo quedó la sesión (el estado de `/api/youtube/session`).
pub const EVENT: &str = "danplay://youtube-session";
/// Entrar en Google para YouTube y volver a YouTube; con la sesión ya
/// iniciada (`passive`), va directa.
const START: &str = "https://accounts.google.com/ServiceLogin?service=youtube&passive=true&hl=es\
                     &continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue\
                     %26app%3Ddesktop%26hl%3Des%26next%3D%252F";
/// Cada cuánto se mira si ya entró.
const WATCH: Duration = Duration::from_millis(1500);

/// La ventana se está cerrando (guardando): ni se vigila ni se cierra dos veces.
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Abre la ventana de YouTube (o la trae delante si ya está).
#[tauri::command]
pub fn youtube_sign_in(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    CLOSING.store(false, Ordering::SeqCst);
    let url = START.parse().map_err(|e| format!("{e}"))?;
    let window = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::External(url))
        .title("YouTube · entra con tu cuenta (la ventana se cierra sola)")
        .inner_size(980.0, 780.0)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    // cerrarla a mano: se guarda lo que haya antes de que se vaya
    let handle = app.clone();
    window.on_window_event(move |e| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = e
            && !CLOSING.swap(true, Ordering::SeqCst)
        {
            api.prevent_close();
            let handle = handle.clone();
            std::thread::spawn(move || finish(&handle, false));
        }
    });
    let handle = app.clone();
    std::thread::Builder::new()
        .name("danplay-youtube".into())
        .spawn(move || watch(&handle))
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Olvida la sesión: las cookies guardadas y las de la ventana.
#[tauri::command]
pub async fn youtube_sign_out(app: AppHandle) -> Result<serde_json::Value, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // las cookies están en el almacén que comparten todas las ventanas
        if let Some(w) = handle.get_webview_window("main") {
            for c in w.cookies().unwrap_or_default() {
                if c.domain().is_some_and(ours) {
                    let _ = w.delete_cookie(c);
                }
            }
        }
        let core = handle.state::<Core>();
        let status = serde_json::Value::Object(ys::forget(core.server()));
        let _ = handle.emit(EVENT, status.clone());
        status
    })
    .await
    .map_err(|e| e.to_string())
}

fn ours(domain: &str) -> bool {
    let d = domain.trim_start_matches('.');
    ["youtube.com", "google.com"]
        .iter()
        .any(|site| d == *site || d.ends_with(&format!(".{site}")))
}

/// Mira cada poco si ya entró: con la sesión iniciada y de vuelta en
/// YouTube, guarda y cierra.
fn watch(app: &AppHandle) {
    loop {
        std::thread::sleep(WATCH);
        if CLOSING.load(Ordering::SeqCst) {
            return;
        }
        let Some(w) = app.get_webview_window(LABEL) else {
            return;
        };
        let home = w
            .url()
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .is_some_and(|h| h == "www.youtube.com" || h == "m.youtube.com");
        if home && signed_in(&cookies(&w)) && !CLOSING.swap(true, Ordering::SeqCst) {
            finish(app, true);
            return;
        }
    }
}

/// Las cookies de YouTube y Google de la ventana.
fn cookies(w: &WebviewWindow) -> Vec<ys::Cookie> {
    w.cookies()
        .unwrap_or_default()
        .iter()
        .filter(|c| c.domain().is_some_and(ours))
        .map(convert)
        .collect()
}

fn signed_in(cookies: &[ys::Cookie]) -> bool {
    ys::signed_in(&ys::netscape(cookies))
}

fn convert(c: &Cookie<'static>) -> ys::Cookie {
    ys::Cookie {
        domain: c.domain().unwrap_or_default().to_owned(),
        path: c.path().unwrap_or("/").to_owned(),
        secure: c.secure().unwrap_or(false),
        http_only: c.http_only().unwrap_or(false),
        expires: c
            .expires()
            .and_then(tauri::webview::cookie::Expiration::datetime)
            .map_or(0, tauri::webview::cookie::time::OffsetDateTime::unix_timestamp),
        name: c.name().to_owned(),
        value: c.value().to_owned(),
    }
}

/// Guarda las cookies (si entró con su cuenta), avisa y cierra la ventana.
fn finish(app: &AppHandle, entered: bool) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    let got = cookies(&w);
    let core = app.state::<Core>();
    let server = core.server();
    let text = ys::netscape(&got);
    // sin la cuenta iniciada no sirven: lo que hubiera (la de un navegador) sigue
    let status = if ys::invalid(&text).is_none() && ys::signed_in(&text) {
        match ys::save_cookies(server, &text) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("no pude guardar la sesión de YouTube: {e}");
                ys::status(server)
            }
        }
    } else {
        ys::status(server)
    };
    let mut status = serde_json::Value::Object(status);
    status["closed_by"] = if entered { "app" } else { "person" }.into();
    let _ = app.emit(EVENT, status);
    let _ = w.destroy();
}
