//! La sesión de YouTube que usa yt-dlp para bajar.
//!
//! Sin sesión, tras unas cuantas descargas seguidas YouTube contesta «Sign in
//! to confirm you're not a bot» y no deja bajar nada más durante un rato: la
//! lista del domingo se quedaba a medias. Con las cookies de una sesión
//! iniciada, no. Hay dos maneras de dárselas:
//!
//! - **la ventana de YouTube** de la app (escritorio): la persona entra con
//!   su cuenta, la cierra, y sus cookies de YouTube se guardan aquí en el
//!   formato de Netscape que lee yt-dlp (`--cookies`), solo para su dueño;
//! - **la sesión de un navegador** suyo: yt-dlp las lee de él al bajar
//!   (`--cookies-from-browser`), sin copiarlas.
//!
//! Aquí va lo que no depende de la app: el archivo de cookies (escribirlo,
//! comprobarlo, saber si hay sesión) y qué navegadores hay en el equipo.
use std::fmt::Write as _;
use std::path::Path;

/// El archivo de cookies, en la carpeta de configuración (como ai.json).
pub const COOKIES: &str = "youtube-cookies.txt";
/// Qué sesión se usa: `{"source": "window"|"browser", "browser": "firefox"}`.
pub const SETTINGS: &str = "youtube-session.json";
/// Más que esto no es un archivo de cookies de YouTube.
pub const MAX_BYTES: usize = 512 * 1024;

/// Los navegadores que yt-dlp sabe leer: (su nombre para yt-dlp, para la gente).
pub const BROWSERS: &[(&str, &str)] = &[
    ("firefox", "Firefox"),
    ("chrome", "Google Chrome"),
    ("chromium", "Chromium"),
    ("brave", "Brave"),
    ("edge", "Microsoft Edge"),
    ("opera", "Opera"),
    ("vivaldi", "Vivaldi"),
    ("safari", "Safari"),
];

/// Las cookies que cuentan como «sesión iniciada» en YouTube.
const SIGNED_IN: &[&str] = &[
    "SAPISID",
    "__Secure-3PAPISID",
    "__Secure-1PAPISID",
    "LOGIN_INFO",
];

/// El nombre para la gente de un navegador, o None si yt-dlp no lo lee.
pub fn browser_name(id: &str) -> Option<&'static str> {
    BROWSERS
        .iter()
        .find(|(b, _)| *b == id)
        .map(|(_, name)| *name)
}

/// Una cookie tal como la da la ventana.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cookie {
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    /// segundos desde 1970; 0, de sesión
    pub expires: i64,
    pub name: String,
    pub value: String,
}

/// Si la cookie es de YouTube o de Google (lo demás no se guarda).
fn ours(domain: &str) -> bool {
    let d = domain.trim_start_matches('.').to_ascii_lowercase();
    ["youtube.com", "google.com"]
        .iter()
        .any(|site| d == *site || d.ends_with(&format!(".{site}")))
}

/// Un campo sin tabuladores ni saltos (romperían la línea).
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

/// Las cookies de YouTube y Google en el formato de Netscape que lee yt-dlp.
pub fn netscape(cookies: &[Cookie]) -> String {
    let mut out = String::from(
        "# Netscape HTTP Cookie File\n# Las guarda DanPlay para bajar de YouTube: no las compartas.\n",
    );
    for c in cookies {
        if c.name.is_empty() || !ours(&c.domain) {
            continue;
        }
        // la del sitio entero llega a veces sin su punto («youtube.com»): sin
        // él, yt-dlp no la mandaría a www.youtube.com
        let mut domain = clean(&c.domain);
        if matches!(domain.as_str(), "youtube.com" | "google.com") {
            domain.insert(0, '.');
        }
        let prefix = if c.http_only { "#HttpOnly_" } else { "" };
        let flag = if domain.starts_with('.') {
            "TRUE"
        } else {
            "FALSE"
        };
        let path = if c.path.is_empty() {
            "/".to_owned()
        } else {
            clean(&c.path)
        };
        let secure = if c.secure { "TRUE" } else { "FALSE" };
        let _ = writeln!(
            out,
            "{prefix}{domain}\t{flag}\t{path}\t{secure}\t{}\t{}\t{}",
            c.expires.max(0),
            clean(&c.name),
            clean(&c.value)
        );
    }
    out
}

/// Los nombres de las cookies del archivo que son de YouTube.
fn youtube_names(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|line| {
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
        if line.starts_with('#') {
            return None;
        }
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() == 7 && f[0].trim_start_matches('.').ends_with("youtube.com")).then(|| f[5])
    })
}

/// Si el archivo trae una sesión iniciada en YouTube.
pub fn signed_in(text: &str) -> bool {
    youtube_names(text).any(|n| SIGNED_IN.contains(&n))
}

/// Cuántas cookies de YouTube trae.
pub fn count(text: &str) -> usize {
    youtube_names(text).count()
}

/// Por qué no vale como archivo de cookies, o None si vale.
pub fn invalid(text: &str) -> Option<&'static str> {
    if text.len() > MAX_BYTES {
        return Some("demasiado grande para ser un archivo de cookies");
    }
    if count(text) == 0 {
        return Some("no trae ninguna cookie de YouTube");
    }
    None
}

/// Dónde guarda cada navegador sus perfiles, desde la carpeta de usuario.
fn profile_dirs(id: &str) -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        match id {
            "firefox" => &["Library/Application Support/Firefox"],
            "chrome" => &["Library/Application Support/Google/Chrome"],
            "chromium" => &["Library/Application Support/Chromium"],
            "brave" => &["Library/Application Support/BraveSoftware/Brave-Browser"],
            "edge" => &["Library/Application Support/Microsoft Edge"],
            "opera" => &["Library/Application Support/com.operasoftware.Opera"],
            "vivaldi" => &["Library/Application Support/Vivaldi"],
            "safari" => &["Library/Containers/com.apple.Safari", "Library/Cookies"],
            _ => &[],
        }
    } else if cfg!(windows) {
        match id {
            "firefox" => &["AppData/Roaming/Mozilla/Firefox"],
            "chrome" => &["AppData/Local/Google/Chrome/User Data"],
            "chromium" => &["AppData/Local/Chromium/User Data"],
            "brave" => &["AppData/Local/BraveSoftware/Brave-Browser/User Data"],
            "edge" => &["AppData/Local/Microsoft/Edge/User Data"],
            "opera" => &["AppData/Roaming/Opera Software/Opera Stable"],
            "vivaldi" => &["AppData/Local/Vivaldi/User Data"],
            _ => &[],
        }
    } else {
        match id {
            "firefox" => &[
                ".mozilla/firefox",
                "snap/firefox/common/.mozilla/firefox",
                ".var/app/org.mozilla.firefox/.mozilla/firefox",
            ],
            "chrome" => &[".config/google-chrome"],
            "chromium" => &[".config/chromium", "snap/chromium/common/chromium"],
            "brave" => &[".config/BraveSoftware/Brave-Browser"],
            "edge" => &[".config/microsoft-edge"],
            "opera" => &[".config/opera"],
            "vivaldi" => &[".config/vivaldi"],
            _ => &[],
        }
    }
}

/// Los navegadores con perfil en esta carpeta de usuario, en el orden de
/// `BROWSERS` (Firefox primero: es el que yt-dlp lee en todos los sistemas
/// sin pedir permisos ni llaveros).
pub fn installed(home: &Path) -> Vec<&'static str> {
    BROWSERS
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| profile_dirs(id).iter().any(|d| home.join(d).is_dir()))
        .collect()
}

/// Una copia del archivo de cookies para una sola llamada a yt-dlp; se borra
/// al soltarla. yt-dlp reescribe al terminar el archivo que se le pasa, y
/// varias llamadas a la vez (las búsquedas de una tarjeta van en paralelo)
/// lo podían dejar a medias.
pub struct RunCopy(tempfile::TempPath);

impl RunCopy {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// La copia de `src` para una llamada (nace solo para su dueño).
pub fn run_copy(src: &Path) -> std::io::Result<RunCopy> {
    use std::io::Write as _;
    let text = std::fs::read(src)?;
    let mut tmp = tempfile::Builder::new()
        .prefix("danplay-yt-cookies-")
        .suffix(".txt")
        .tempfile()?;
    tmp.write_all(&text)?;
    tmp.as_file().sync_all()?;
    Ok(RunCopy(tmp.into_temp_path()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cookie(domain: &str, name: &str, http_only: bool) -> Cookie {
        Cookie {
            domain: domain.into(),
            path: "/".into(),
            secure: true,
            http_only,
            expires: 1_900_000_000,
            name: name.into(),
            value: "v\tx".into(),
        }
    }

    #[test]
    fn only_youtube_and_google_go_to_the_file() {
        let text = netscape(&[
            cookie(".youtube.com", "SAPISID", false),
            cookie(".youtube.com", "HSID", true),
            cookie("accounts.google.com", "LSID", true),
            cookie("youtube.com", "SID", false),
            cookie(".example.com", "X", false),
            cookie(".notyoutube.com", "Y", false),
        ]);
        assert!(text.starts_with("# Netscape HTTP Cookie File\n"));
        assert!(text.contains(".youtube.com\tTRUE\t/\tTRUE\t1900000000\tSAPISID\tvx\n"));
        assert!(text.contains("#HttpOnly_.youtube.com\tTRUE\t/\tTRUE\t1900000000\tHSID\tvx\n"));
        assert!(text.contains("#HttpOnly_accounts.google.com\tFALSE\t/"));
        assert!(text.contains("\n.youtube.com\tTRUE\t/\tTRUE\t1900000000\tSID\t"));
        assert!(!text.contains("example") && !text.contains("notyoutube"));
        assert!(signed_in(&text));
        assert_eq!(count(&text), 3);
        assert!(invalid("hola").is_some());
        assert_eq!(invalid(&text), None);
    }

    #[test]
    fn without_a_sign_in_cookie_there_is_no_session() {
        let text = netscape(&[cookie(".youtube.com", "VISITOR_INFO1_LIVE", true)]);
        assert!(!signed_in(&text));
        assert_eq!(count(&text), 1);
        assert!(invalid("# Netscape HTTP Cookie File\n").is_some());
        assert!(invalid(&"x".repeat(MAX_BYTES + 1)).is_some());
    }

    #[test]
    fn each_call_gets_its_own_copy_that_goes_away() {
        let dir = tempfile::tempdir().expect("carpeta");
        let src = dir.path().join(COOKIES);
        std::fs::write(&src, "hola").expect("archivo");
        let copy = run_copy(&src).expect("copia");
        let path = copy.path().to_path_buf();
        assert_ne!(path, src);
        assert_eq!(std::fs::read_to_string(&path).expect("leer"), "hola");
        drop(copy);
        assert!(!path.exists());
    }

    #[test]
    fn the_browsers_are_found_by_their_profiles() {
        let home = tempfile::tempdir().expect("carpeta");
        assert!(installed(home.path()).is_empty());
        let firefox = profile_dirs("firefox")[0];
        std::fs::create_dir_all(home.path().join(firefox)).expect("perfil");
        assert_eq!(installed(home.path()), vec!["firefox"]);
        assert_eq!(browser_name("firefox"), Some("Firefox"));
        assert_eq!(browser_name("netscape"), None);
    }
}
