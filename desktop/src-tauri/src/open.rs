//! Abrir canciones desde fuera de DanPlay.
//!
//! Es lo que hace que sirvan de algo el «Abrir con DanPlay» del explorador de
//! archivos, el doble clic cuando DanPlay es el reproductor predeterminado y
//! un `danplay-app cancion.mp3` desde la terminal. El sistema arranca la
//! aplicacion pasandole las rutas; si ya estaba abierta, se las manda a la que
//! corre (eso lo resuelve el plugin de instancia unica).
//!
//! Lo que llega por aqui NO tiene por que estar en la biblioteca: puede ser un
//! archivo de las descargas, de un pincho o de una carpeta que DanPlay no
//! vigila. Suena igual. Y si resulta que si esta indexado, se reproduce como
//! la cancion que es —con su id, su caratula y sus estrellas— en vez de como
//! un archivo suelto.
use crate::core::{self, Address, Core};
use crate::queue::{self, Track};
use crate::tray;
use serde_json::json;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// «La lista del reproductor ha cambiado».
///
/// Lo escucha la interfaz para refrescarla cuando esta abierta: si no, se
/// carga al entrar y se queda quieta mientras van llegando canciones nuevas
/// por detras. Solo cambia al abrir algo desde fuera, y de eso nos enteramos
/// aqui, asi que el aviso sale de aqui.
pub const RECENT_EVENT: &str = "danplay://recent";

/// Las extensiones que reconoce la biblioteca (`EXTENSIONS` de
/// `library/src/config.rs`).
pub const EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "m4a", "ogg", "opus", "aac", "wma"];

pub fn is_audio(path: impl AsRef<Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .is_some_and(|e| EXTENSIONS.contains(&e.as_str()))
}

/// Los archivos de audio que vengan en la linea de ordenes.
///
/// Se filtra a conciencia. Por aqui pasan tambien los argumentos que meten el
/// sistema y las bibliotecas graficas (`--no-sandbox`, `--gdk-…`), y ponerse a
/// reproducir cualquier cosa que aparezca seria un fallo con forma de agujero:
/// solo entra lo que existe, es un archivo y tiene extension de audio.
///
/// Los argumentos llegan tal cual los da el sistema (`OsString`): un nombre
/// en Latin-1 no es UTF-8, y leerlos como `String` hacia panic y la app ni
/// arrancaba. Una ruta relativa se entiende desde `cwd`, la carpeta de quien
/// la mando: con DanPlay ya abierto es la de la segunda instancia, no la de
/// la primera.
pub fn files_in<I: IntoIterator<Item = OsString>>(args: I, cwd: Option<&Path>) -> Vec<String> {
    args.into_iter()
        .map(PathBuf::from)
        .filter(|a| !a.as_os_str().as_encoded_bytes().starts_with(b"-"))
        .filter(|a| is_audio(a))
        .map(|a| match cwd {
            Some(dir) if a.is_relative() => dir.join(a),
            _ => a,
        })
        // canonicalize hace dos cosas de una: comprueba que existe y deja la
        // ruta en la forma en que la guarda el indice, para poder buscarla
        .filter_map(|a| std::fs::canonicalize(&a).ok())
        .filter(|p| p.is_file())
        // La cola, el nucleo y la interfaz hablan en texto (JSON): un nombre
        // que no es UTF-8 no se puede pasar sin cambiarlo, y cambiado ya no
        // es el archivo. Se dice y se deja fuera, en vez de fallar despues
        // con un «no encuentro» que no explica nada.
        .filter_map(|p| match p.into_os_string().into_string() {
            Ok(path) => Some(path),
            Err(raw) => {
                log::warn!("no se puede abrir {}: el nombre no es UTF-8", Path::new(&raw).display());
                None
            }
        })
        .collect()
}

/// «Se abrio un archivo de una secuencia»: la interfaz ofrece abrirla entera
/// (sus pistas, su clic, sus partes). Lleva la carpeta.
pub const SEQUENCE_EVENT: &str = "danplay://sequence";

/// «Se abrio un .danpista» (la cancion con sus pistas, como la que se manda
/// al celular): la interfaz lo trae a la biblioteca. Lleva su ruta.
pub const BUNDLE_EVENT: &str = "danplay://danpista";

/// Los `.danpista` abiertos desde fuera que la interfaz aun no ha recogido:
/// con la app cerrada, el aviso sale antes de que la ventana escuche. Al
/// montarse los pide (`take_opened_bundles`); despues le llegan por el aviso.
#[derive(Default)]
pub struct OpenedBundles(pub std::sync::Mutex<Vec<String>>);

/// Los `.danpista` que vengan en la linea de ordenes: los que existen, por su
/// ruta entera. Con el mismo cuidado que `files_in`.
pub fn bundles_in<I: IntoIterator<Item = OsString>>(args: I, cwd: Option<&Path>) -> Vec<String> {
    args.into_iter()
        .map(PathBuf::from)
        .filter(|a| !a.as_os_str().as_encoded_bytes().starts_with(b"-"))
        .filter(|a| {
            a.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("danpista"))
        })
        .map(|a| match cwd {
            Some(dir) if a.is_relative() => dir.join(a),
            _ => a,
        })
        .filter_map(|a| std::fs::canonicalize(&a).ok())
        .filter(|p| p.is_file())
        .filter_map(|p| p.into_os_string().into_string().ok())
        .collect()
}

/// Abre esos `.danpista`: enseña la ventana y se lo dice a la interfaz, que
/// los trae a la biblioteca (con su avance y sus avisos).
pub fn open_bundles(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    if let Some(pending) = app.try_state::<OpenedBundles>() {
        pending
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend(paths.iter().cloned());
    }
    tray::show_main(app);
    for path in paths {
        let _ = app.emit(BUNDLE_EVENT, path);
    }
}

/// Los `.danpista` abiertos desde fuera que quedan por recoger (y se vacia).
#[tauri::command]
pub fn take_opened_bundles(pending: tauri::State<'_, OpenedBundles>) -> Vec<String> {
    std::mem::take(&mut *pending.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}

// ------------------------------------------------- sonar sin abrir la ventana

/// Lo abierto desde fuera suena sin enseñar la ventana (encendido salvo que
/// se apague en Ajustes).
///
/// Quien va abriendo canciones desde el explorador quiere oirlas, no que cada
/// clic le ponga el reproductor entero delante de lo que estaba haciendo. La
/// cancion se ve y se controla igual: en el icono de la bandeja, en los
/// controles multimedia del sistema y en la ventanita.
static IN_BACKGROUND: AtomicBool = AtomicBool::new(true);

/// El archivo donde se recuerda que esta apagado, junto al del zoom
/// (`ui_scale.rs`): lo lee el arranque, antes de decidir si enseña la ventana.
const BACKGROUND_FILE: &str = "open-in-background";

fn background_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join(BACKGROUND_FILE))
}

/// Al arrancar: lo que se dejo elegido (encendido si no hay nada).
pub fn load_background(app: &AppHandle) {
    let off = background_file(app)
        .and_then(|f| std::fs::read_to_string(f).ok())
        .is_some_and(|s| s.trim() == "off");
    IN_BACKGROUND.store(!off, Ordering::Relaxed);
}

pub fn in_background() -> bool {
    IN_BACKGROUND.load(Ordering::Relaxed)
}

/// Si lo abierto desde fuera suena sin enseñar la ventana.
#[tauri::command]
pub fn open_in_background() -> bool {
    in_background()
}

/// Lo enciende o lo apaga, y lo recuerda.
#[tauri::command]
pub fn set_open_in_background(app: AppHandle, on: bool) -> Result<bool, String> {
    let file = background_file(&app).ok_or("no encuentro la carpeta de ajustes")?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("no pude guardarlo: {e}"))?;
    }
    std::fs::write(&file, if on { "on" } else { "off" }).map_err(|e| format!("no pude guardarlo: {e}"))?;
    IN_BACKGROUND.store(on, Ordering::Relaxed);
    Ok(on)
}

/// Despues de poner a sonar lo abierto: si hay que enseñar la ventana.
///
/// Se enseña si la opcion esta apagada, si es la pista de una secuencia (la
/// ventana ofrece abrirla entera, y eso hay que verlo) y si no hay bandeja: sin
/// icono, la app quedaria sonando sin forma de verla ni de pararla.
pub fn shows_window(background: bool, sequence: bool, tray: bool) -> bool {
    !background || sequence || !tray
}

/// Lo mas que entra en la cola desde una carpeta.
const MAX_FOLDER: usize = 1000;

/// El orden en que se ven los archivos: sin mayusculas y con los numeros
/// por su valor («2 Coro» antes que «10 Final»).
fn natural_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 8);
    let mut digits = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if !digits.is_empty() {
            let _ = write!(out, "{digits:0>12}");
            digits.clear();
        }
        out.push(c);
    }
    if !digits.is_empty() {
        let _ = write!(out, "{digits:0>12}");
    }
    out
}

/// Los archivos de audio de una carpeta, en orden.
fn audio_in(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(String, String)> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_audio(p))
        .filter(|p| {
            !p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
        })
        .filter_map(|p| {
            let key = natural_key(&p.file_name()?.to_string_lossy());
            Some((key, p.into_os_string().into_string().ok()?))
        })
        .collect();
    found.sort();
    found.truncate(MAX_FOLDER);
    found.into_iter().map(|(_, p)| p).collect()
}

/// Lo que va a la cola al abrir `paths`: con un solo archivo, toda su
/// carpeta (como cualquier reproductor: abres una y siguen las de al lado),
/// empezando por ella; con varios, esos. Devuelve la lista y donde empezar.
pub fn with_folder(paths: Vec<String>) -> (Vec<String>, usize) {
    if paths.len() != 1 {
        return (paths, 0);
    }
    let Some(dir) = Path::new(&paths[0]).parent() else {
        return (paths, 0);
    };
    let all = audio_in(dir);
    match all.iter().position(|p| p == &paths[0]) {
        Some(at) => (all, at),
        None => (paths, 0),
    }
}

/// La carpeta de la secuencia de ese archivo, si es una pista de una: una
/// carpeta con al menos tres audios y un proyecto de Ableton (al lado o en
/// la de arriba), o que se llame como las de pistas (MultiTracks, Stems).
pub fn sequence_of(path: &str) -> Option<String> {
    let dir = Path::new(path).parent()?;
    if audio_in(dir).len() < 3 {
        return None;
    }
    let has_project = |d: &Path| {
        std::fs::read_dir(d).is_ok_and(|mut it| {
            it.any(|e| {
                e.ok()
                    .and_then(|e| e.path().extension().map(|x| x.eq_ignore_ascii_case("als")))
                    .unwrap_or(false)
            })
        })
    };
    let name = dir.file_name()?.to_string_lossy().to_lowercase();
    let tracks_like = ["multitracks", "multitrack", "stems", "tracks", "pistas"].contains(&name.as_str());
    let song = if has_project(dir) {
        dir
    } else if dir.parent().is_some_and(has_project) || tracks_like {
        dir.parent().unwrap_or(dir)
    } else {
        return None;
    };
    song.to_str().map(str::to_string)
}

/// El nombre del archivo, sin carpeta ni extension. Es lo que se enseña
/// mientras no haya nada mejor.
fn name_of(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map_or_else(|| path.to_string(), |s| s.to_string_lossy().into_owned())
}

/// Una cancion que no sale de la biblioteca.
///
/// El id es negativo a proposito: los de la biblioteca son positivos, asi que
/// no hay forma de que se confundan ni de que «saltar a la cancion 3» acabe
/// en un archivo suelto.
fn loose(path: &str, position: usize) -> Track {
    Track {
        id: -(position as i64 + 1),
        title: name_of(path),
        artist: String::new(),
        // 0.0 no es «dura cero»: es «no lo se». El reproductor la saca del
        // propio archivo al abrirlo.
        duration: 0.0,
        blur: false,
        path: Some(path.to_string()),
    }
}

/// Apunta en el nucleo que esas rutas van a sonar y devuelve la mejor version
/// de cada una.
///
/// El nucleo hace dos cosas de una: si el archivo esta en la biblioteca
/// devuelve la cancion de verdad —con su caratula y sus estrellas—, y si no,
/// le lee las etiquetas y le da un id propio. En los dos casos la apunta en la
/// lista del reproductor, que es de donde sale el historial. Ver
/// `library/src/external.rs`.
fn track_of(song: Option<&serde_json::Value>, path: &str, position: usize) -> Track {
    match song.filter(|s| !s.is_null()) {
        // el nucleo la conoce: se reproduce con su id de verdad, pero
        // conservando la ruta que nos dieron para no volver a resolverla
        Some(song) => Track {
            id: song.get("id").and_then(serde_json::Value::as_i64).unwrap_or(0),
            title: song
                .get("title")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(&name_of(path))
                .to_string(),
            artist: song.get("artist").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            duration: song.get("duration").and_then(serde_json::Value::as_f64).unwrap_or(0.0),
            blur: song
                .get("blur")
                .is_some_and(|v| v.as_bool() == Some(true) || v.as_i64() == Some(1)),
            path: Some(path.to_string()),
        },
        None => loose(path, position),
    }
}

/// `paths` como canciones para la cola. La de `opened` se apunta como
/// escuchada (sube a la lista del reproductor); las demas (el resto de su
/// carpeta) solo se describen, en una sola peticion.
async fn describe(address: &Address, paths: &[String], opened: usize) -> Vec<Track> {
    // Un solo plazo para todas: con el nucleo colgado, esperar el tope de
    // cada peticion por cada archivo eran minutos sin sonar nada. Lo que no
    // llegue a tiempo suena como archivo suelto.
    let deadline = Instant::now() + core::QUICK;
    let ask = |route: &'static str, body: serde_json::Value| {
        let left = deadline.saturating_duration_since(Instant::now());
        async move {
            if left.is_zero() {
                return None;
            }
            core::request_within(address, "POST", route, Some(body.to_string()), left)
                .await
                .ok()
                .filter(|(status, ..)| *status == 200)
                .and_then(|(_, bytes, _)| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        }
    };
    let first = ask("/api/external/play", json!({ "path": paths[opened] }))
        .await
        .and_then(|v| v.get("song").cloned());
    let rest = if paths.len() > 1 {
        ask("/api/external/describe", json!({ "paths": paths }))
            .await
            .and_then(|v| v.get("songs").and_then(|s| s.as_array().cloned()))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let song = if i == opened { first.as_ref() } else { rest.get(i) };
            track_of(song, path, i)
        })
        .collect()
}

/// Cuanto se espera al nucleo antes de reproducir sin sus datos.
///
/// Al arrancar en frio tarda un momento en levantarse. Pasado esto se
/// reproduce igual: mas vale sonar con el nombre del archivo por titulo que
/// quedarse callado esperando.
const WAIT: Duration = Duration::from_secs(6);

/// Pone a sonar esos archivos y, si toca (`shows_window`), enseña la ventana.
pub fn play(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let app = app.clone();
    // Una pista de una secuencia (el «Click Track.wav» de MultiTracks): suena
    // sola y la interfaz ofrece abrir la secuencia entera. Si no, con un
    // archivo, toda su carpeta a la cola.
    let sequence = if paths.len() == 1 { sequence_of(&paths[0]) } else { None };
    let (paths, opened) = if sequence.is_some() {
        (paths, 0)
    } else {
        with_folder(paths)
    };
    // En un hilo aparte: esto se llama desde el arranque y desde el aviso de
    // segunda instancia, y ninguno de los dos puede quedarse esperando al
    // nucleo.
    std::thread::spawn(move || {
        let items = match app.try_state::<Core>() {
            Some(core) => {
                let address = core.address.clone();
                let deadline = Instant::now() + WAIT;
                tauri::async_runtime::block_on(async {
                    // cada consulta, como mucho lo que quede del plazo: antes
                    // una sola podia esperar el minuto entero del puente
                    loop {
                        let left = deadline.saturating_duration_since(Instant::now());
                        if left.is_zero() || tokio::time::timeout(left, core.ready()).await.unwrap_or(false) {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(150).min(left)).await;
                    }
                    describe(&address, &paths, opened).await
                })
            }
            None => paths.iter().enumerate().map(|(i, p)| loose(p, i)).collect(),
        };
        let start = items.get(opened).map(|t| t.id);

        if let Some(playback) = app.try_state::<queue::Playback>() {
            playback.send(queue::Command::SetQueue {
                items,
                start,
                // El «Ir a» del reproductor lleva a la lista donde se van
                // acumulando las canciones abiertas desde fuera.
                origin: Some(json!({ "kind": "player", "label": "el reproductor" })),
            });
        }
        let _ = app.emit(RECENT_EVENT, ());
        let is_sequence = sequence.is_some();
        if let Some(folder) = sequence {
            let _ = app.emit(SEQUENCE_EVENT, folder);
        }
        // Con la ventana ya a la vista no se toca (ni se le roba el foco a
        // lo que estes haciendo): solo cambia lo que suena.
        if shows_window(in_background(), is_sequence, tray::available(&app)) {
            tray::show_main(&app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_danpista_on_the_command_line_is_recognised() {
        let dir = std::env::temp_dir().join(format!("danplay-danpista-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("carpeta");
        let file = dir.join("Barak - Mi Gozo.DanPista");
        std::fs::write(&file, b"zip").expect("archivo");
        let song = dir.join("cancion.mp3");
        std::fs::write(&song, b"mp3").expect("archivo");
        let args = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        // por su extension (sin mirar mayusculas), relativa a quien la manda,
        // y solo si existe; lo demas (opciones, canciones) no es suyo
        let got = bundles_in(
            args(&[
                "--no-sandbox",
                "Barak - Mi Gozo.DanPista",
                "cancion.mp3",
                "no-esta.danpista",
            ]),
            Some(&dir),
        );
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].ends_with("Barak - Mi Gozo.DanPista"));
        // y no es una cancion: no va a la cola
        assert!(
            !files_in(args(&["Barak - Mi Gozo.DanPista"]), Some(&dir))
                .iter()
                .any(|f| f.contains("DanPista"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_audio_files_that_exist() {
        let dir = std::env::temp_dir().join("danplay-open");
        std::fs::create_dir_all(&dir).unwrap();
        let song = dir.join("cancion.mp3");
        std::fs::write(&song, b"no es un mp3 de verdad, pero existe").unwrap();
        let text = dir.join("notas.txt");
        std::fs::write(&text, b"").unwrap();

        let found = files_in(
            vec![
                song.clone().into_os_string(),
                text.clone().into_os_string(),
                dir.join("no-existe.mp3").into_os_string(),
                "--no-sandbox".into(),
                dir.clone().into_os_string(), // una carpeta, no un archivo
            ],
            None,
        );
        assert_eq!(found.len(), 1, "solo deberia entrar el mp3 que existe: {found:?}");
        assert!(found[0].ends_with("cancion.mp3"));

        let _ = std::fs::remove_file(&song);
        let _ = std::fs::remove_file(&text);
    }

    #[test]
    fn an_argument_that_is_a_flag_never_plays() {
        // el sistema y GTK meten los suyos; ninguno debe acabar sonando
        assert_eq!(
            files_in(vec!["--gdk-debug=misc".into(), "-psn_0_12345".into()], None),
            Vec::<String>::new()
        );
    }

    /// Una ruta relativa se entiende desde la carpeta de quien la mando (la
    /// segunda instancia), no desde la de la app que ya estaba abierta.
    #[test]
    fn a_relative_path_is_read_from_the_sender_folder() {
        let dir = std::env::temp_dir().join("danplay-open-relative");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("aqui.mp3"), b"existe").unwrap();
        let found = files_in(vec!["aqui.mp3".into()], Some(&dir));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with("aqui.mp3"));
        assert_eq!(
            files_in(vec!["aqui.mp3".into()], Some(Path::new("/no/existe"))),
            Vec::<String>::new()
        );
        let _ = std::fs::remove_file(dir.join("aqui.mp3"));
    }

    /// Un nombre que no es UTF-8 (Latin-1, de un disco viejo) no tumba nada:
    /// antes, leer los argumentos como texto hacia panic y la app ni
    /// arrancaba. Se deja fuera (no se puede pasar a la cola sin cambiarlo)
    /// y lo demas entra igual.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf8_does_not_panic() {
        use std::os::unix::ffi::OsStringExt;
        let dir = std::env::temp_dir().join("danplay-open-latin1");
        std::fs::create_dir_all(&dir).unwrap();
        let latin1 = dir.join(OsString::from_vec(b"canci\xf3n.mp3".to_vec()));
        std::fs::write(&latin1, b"existe").unwrap();
        let fine = dir.join("cancion.mp3");
        std::fs::write(&fine, b"existe").unwrap();
        let found = files_in(
            vec![latin1.clone().into_os_string(), fine.clone().into_os_string()],
            None,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with("cancion.mp3"));
        let _ = std::fs::remove_file(&latin1);
        let _ = std::fs::remove_file(&fine);
    }

    #[test]
    fn loose_songs_get_ids_that_cannot_collide_with_the_library() {
        let a = loose("/musica/Una Cancion.mp3", 0);
        let b = loose("/musica/Otra.flac", 1);
        assert!(a.id < 0 && b.id < 0, "los de la biblioteca son positivos");
        assert_ne!(a.id, b.id, "dos archivos, dos ids");
        assert_eq!(a.title, "Una Cancion", "sin carpeta ni extension");
        assert_eq!(a.path.as_deref(), Some("/musica/Una Cancion.mp3"));
    }

    #[test]
    fn opening_one_file_queues_its_whole_folder_in_order() {
        let dir = std::env::temp_dir().join(format!("danplay-open-folder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("carpeta");
        for name in ["10 Final.mp3", "2 Coro.mp3", "1 Intro.flac", "notas.txt", ".oculta.mp3"] {
            std::fs::write(dir.join(name), b"existe").expect("archivo");
        }
        let chorus = dir.join("2 Coro.mp3").to_string_lossy().into_owned();
        let (list, at) = with_folder(vec![chorus.clone()]);
        let names: Vec<_> = list.iter().map(|p| name_of(p)).collect();
        assert_eq!(
            names,
            ["1 Intro", "2 Coro", "10 Final"],
            "por su numero, sin lo que no es audio"
        );
        assert_eq!(list[at], chorus, "empieza por la que se abrio");
        // varios elegidos a mano: esos y nada mas
        let two = vec![chorus.clone(), dir.join("1 Intro.flac").to_string_lossy().into_owned()];
        assert_eq!(with_folder(two.clone()), (two, 0));
        assert_eq!(
            sequence_of(&chorus),
            None,
            "una carpeta de canciones no es una secuencia"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_track_of_a_sequence_is_recognised() {
        let song = std::env::temp_dir().join(format!("danplay-sequence-{}", std::process::id()));
        let tracks = song.join("MultiTracks");
        std::fs::create_dir_all(&tracks).expect("carpeta");
        for name in ["Click Track.wav", "Guide.wav", "Bass.wav"] {
            std::fs::write(tracks.join(name), b"existe").expect("pista");
        }
        std::fs::write(song.join("MultiTrack.als"), b"gz").expect("proyecto");
        let click = tracks.join("Click Track.wav").to_string_lossy().into_owned();
        assert_eq!(sequence_of(&click).as_deref(), song.to_str());
        let _ = std::fs::remove_dir_all(&song);
    }

    /// Abrir canciones desde fuera no pone la ventana delante, salvo que haga
    /// falta verla.
    #[test]
    fn opening_from_outside_keeps_the_window_away_unless_needed() {
        assert!(!shows_window(true, false, true), "lo normal: suena y ya");
        assert!(shows_window(false, false, true), "con la opcion apagada, como antes");
        assert!(shows_window(true, true, true), "una secuencia ofrece abrirse entera");
        assert!(
            shows_window(true, false, false),
            "sin bandeja no habria forma de volver a la app"
        );
    }

    #[test]
    fn the_extensions_are_the_ones_the_library_knows() {
        assert!(is_audio("x.MP3"), "la extension puede venir en mayusculas");
        assert!(is_audio("/con acentos/canción.flac"));
        assert!(!is_audio("x.txt"));
        assert!(!is_audio("x.mp4"), "el video no lo abre DanPlay");
        assert!(!is_audio("sin-extension"));
    }
}
