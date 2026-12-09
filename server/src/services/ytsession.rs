//! La sesión de YouTube con la que baja yt-dlp (ver `library::ytsession`):
//! dónde se guarda, cuál se usa y lo que se le añade a cada llamada.
//!
//! - `status`: qué sesión hay (la de la ventana, la de un navegador o
//!   ninguna) y qué navegadores hay en el equipo.
//! - `save_cookies`: guarda las de la ventana (0600) y pasa a usarlas.
//! - `use_browser`: pasa a leerlas de un navegador; None, deja de hacerlo.
//! - `forget`: borra lo guardado; se baja sin sesión.
//! - `for_run`: lo que va en la línea de órdenes de yt-dlp.
use crate::app::App;
use library::ytsession as ys;
/// Lo que usa la ventana de la app de escritorio para guardarlas.
pub use library::ytsession::{Cookie, invalid, netscape, signed_in};
use serde_json::{Map, Value, json};
use std::path::PathBuf;

/// El archivo de cookies de la ventana.
pub fn cookies_path(app: &App) -> PathBuf {
    app.config().config_dir.join(ys::COOKIES)
}

fn settings_path(app: &App) -> PathBuf {
    app.config().config_dir.join(ys::SETTINGS)
}

/// Lo elegido: ("window" | "browser" | "", el navegador).
fn chosen(app: &App) -> (String, String) {
    let raw = std::fs::read_to_string(settings_path(app)).unwrap_or_default();
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let browser = text("browser");
    match text("source").as_str() {
        "browser" if ys::browser_name(&browser).is_some() => ("browser".into(), browser),
        "window" => ("window".into(), String::new()),
        _ => (String::new(), String::new()),
    }
}

fn choose(app: &App, source: &str, browser: &str) -> Result<(), String> {
    let text = json!({"source": source, "browser": browser}).to_string();
    library::config::write_private(&settings_path(app), &text).map_err(|e| e.to_string())
}

/// Qué sesión se usa para bajar y qué se puede elegir.
pub fn status(app: &App) -> Map<String, Value> {
    let (source, browser) = chosen(app);
    let cookies = std::fs::read_to_string(cookies_path(app)).unwrap_or_default();
    let window = !cookies.is_empty() && ys::invalid(&cookies).is_none();
    let source = match source.as_str() {
        "window" if window => "window",
        "browser" => "browser",
        _ => "none",
    };
    let home = library::config::home();
    let browsers: Vec<Value> = ys::installed(&home)
        .into_iter()
        .map(|id| json!({"id": id, "name": ys::browser_name(id)}))
        .collect();
    let mut out = Map::new();
    out.insert("source".into(), json!(source));
    out.insert(
        "browser".into(),
        if source == "browser" {
            json!({"id": browser, "name": ys::browser_name(&browser)})
        } else {
            Value::Null
        },
    );
    out.insert(
        "signed_in".into(),
        json!(source == "window" && ys::signed_in(&cookies)),
    );
    out.insert("browsers".into(), Value::Array(browsers));
    out
}

/// Guarda las cookies de la ventana y pasa a usarlas.
pub fn save_cookies(app: &App, text: &str) -> Result<Map<String, Value>, String> {
    if let Some(why) = ys::invalid(text) {
        return Err(why.into());
    }
    library::config::write_private(&cookies_path(app), text).map_err(|e| e.to_string())?;
    choose(app, "window", "")?;
    log::info!(
        "sesión de YouTube guardada: {} cookies, {}",
        ys::count(text),
        if ys::signed_in(text) {
            "con la cuenta iniciada"
        } else {
            "sin cuenta"
        }
    );
    Ok(status(app))
}

/// Lee la sesión de ese navegador al bajar; None vuelve a la de la ventana
/// (si la hay) o a ninguna.
pub fn use_browser(app: &App, browser: Option<&str>) -> Result<Map<String, Value>, String> {
    match browser {
        Some(id) if ys::browser_name(id).is_none() => {
            return Err(format!("yt-dlp no sabe leer las cookies de «{id}»"));
        }
        Some(id) => choose(app, "browser", id)?,
        None => choose(app, "window", "")?,
    }
    Ok(status(app))
}

/// Borra la sesión guardada: se baja sin ella.
pub fn forget(app: &App) -> Map<String, Value> {
    let _ = std::fs::remove_file(cookies_path(app));
    let _ = std::fs::remove_file(settings_path(app));
    status(app)
}

/// Lo que se añade a una llamada a yt-dlp para que vaya con la sesión, y la
/// copia de las cookies que se borra al soltarlo (`Run` tiene que vivir lo
/// que la llamada).
pub struct Run {
    pub args: Vec<String>,
    _copy: Option<ys::RunCopy>,
}

pub fn for_run(app: &App) -> Run {
    let none = Run {
        args: Vec::new(),
        _copy: None,
    };
    let (source, browser) = chosen(app);
    if source == "browser" {
        return Run {
            args: vec!["--cookies-from-browser".into(), browser],
            _copy: None,
        };
    }
    if source != "window" {
        return none;
    }
    let path = cookies_path(app);
    if !path.is_file() {
        return none;
    }
    match ys::run_copy(&path) {
        Ok(copy) => Run {
            args: vec![
                "--cookies".into(),
                copy.path().to_string_lossy().into_owned(),
            ],
            _copy: Some(copy),
        },
        Err(e) => {
            log::warn!("no pude copiar las cookies de YouTube: {e}");
            none
        }
    }
}
