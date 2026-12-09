// DanPlay - envoltorio de escritorio.
//
// El nucleo (el crate `server`) va dentro, en este mismo proceso: el JS le
// habla con `invoke` (ver `core.rs`) y nunca hace HTTP. Sin socket, sin
// puerto y sin otro programa que arrancar.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod associate;
mod beats;
mod core;
mod dependencies;
mod lazy_window;
mod media;
mod open;
mod player;
mod protocol;
mod queue;
mod record;
mod reveal;
mod shape;
mod share;
mod tools;
mod tray;
mod ui_scale;
mod ytlogin;

use std::path::Path;
use tauri::Manager;

/// Lo que merece una línea en el registro. `lofty` (las etiquetas) y
/// `symphonia` (el sonido) avisan de cada rareza de cada archivo —una
/// cabecera Xing sin datos, un ID3 en otra codificación—, y con una
/// biblioteca de unos cientos de canciones eran nueve de cada diez líneas:
/// con la rotación a 1 MB, lo que de verdad contaba un fallo se iba antes de
/// que nadie lo leyera. De ellas, solo los errores.
fn worth_logging(target: &str, level: log::Level) -> bool {
    let chatty = target.starts_with("lofty") || target.starts_with("symphonia");
    !chatty || level <= log::Level::Error
}

/// Los avisos de la app, a un archivo en su carpeta de registros (y ademas a
/// la consola en desarrollo). En Windows, una compilacion de verdad no tiene
/// consola: todo lo que se escribia con `eprintln!` se perdia, y con ello la
/// pista de cualquier fallo que alguien contara.
fn logs() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};
    let mut builder = tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(Target::new(TargetKind::LogDir {
            file_name: Some("danplay".into()),
        }))
        .level(log::LevelFilter::Info)
        // lo de las bibliotecas, solo si es un aviso de verdad
        .level_for("tao", log::LevelFilter::Warn)
        .level_for("wry", log::LevelFilter::Warn)
        .level_for("zbus", log::LevelFilter::Warn)
        .level_for("tracing", log::LevelFilter::Warn)
        .filter(|meta| worth_logging(meta.target(), meta.level()))
        .max_file_size(1 << 20)
        .rotation_strategy(RotationStrategy::KeepSome(3))
        .timezone_strategy(TimezoneStrategy::UseLocal);
    if cfg!(debug_assertions) {
        builder = builder.target(Target::new(TargetKind::Stderr));
    }
    builder.build()
}

/// En una sesion Wayland, GTK3 pinta su propia barra de titulo (la de GNOME,
/// que en KDE desentona) porque no sabe pedirle al escritorio la suya. Por
/// XWayland la pone el escritorio, como en el resto de ventanas, y ademas la
/// ventanita puede colocarse junto al icono de la bandeja. Es lo que ya hacia
/// el AppImage (su arranque fija `GDK_BACKEND=x11`), y el .deb se veia
/// distinto. Solo si hay XWayland y nadie ha elegido otra cosa.
#[cfg(target_os = "linux")]
#[expect(unsafe_code, reason = "set_var antes de que exista ningun otro hilo")]
fn prefer_xwayland() {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    if set("WAYLAND_DISPLAY") && set("DISPLAY") && !set("GDK_BACKEND") {
        // SAFETY: es lo primero de `main`: todavia no hay otros hilos que
        // puedan estar leyendo el entorno a la vez.
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }
}

#[expect(clippy::too_many_lines, reason = "el arranque, en orden: partirlo lo esconde")]
fn main() {
    // Los procesos aparte del nucleo (el detector de pulso, el que separa en
    // pistas) y la foto del catalogo de modelos al empaquetar son esta misma
    // app con un argumento: lo primero, sin ventana ni nada de Tauri.
    if let Some(code) = server::child_process() {
        std::process::exit(code);
    }

    #[cfg(target_os = "linux")]
    prefer_xwayland();

    // OJO: el nucleo NO se arranca aqui. Se arranca dentro de `setup`, que
    // solo corre en la instancia que se queda.
    //
    // Arrancarlo antes parecia inofensivo y no lo era: al abrir una cancion
    // con DanPlay ya abierto, el sistema lanza un segundo proceso, y ese
    // segundo proceso levantaba SU nucleo antes de que el plugin de instancia
    // unica pudiera cortarlo. Hasta la 1.30, con el nucleo aparte, eso se
    // llevaba el socket de la primera; ahora serian dos nucleos (dos
    // vigilantes de carpetas, dos diarios) sobre la misma base.

    // `mut` solo se usa fuera de Linux, donde se añade el plugin de posicion
    #[cfg_attr(target_os = "linux", allow(unused_mut))]
    let mut builder = tauri::Builder::default()
        // El primero de todos, como pide su documentacion: asi corta el
        // arranque antes de que ningun otro plugin toque nada. Sin esto, una
        // segunda instancia dejaba dos nucleos sobre la misma base de datos.
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            // Abrir una cancion con DanPlay ya abierto llega por aqui: el
            // sistema arranca un segundo proceso, este le pasa los argumentos
            // al primero y se va. Una ruta relativa es relativa a donde
            // estaba ese segundo proceso, no a donde esta este.
            let args: Vec<std::ffi::OsString> = args.into_iter().skip(1).map(Into::into).collect();
            let bundles = open::bundles_in(args.iter().cloned(), Some(Path::new(&cwd)));
            let files = open::files_in(args, Some(Path::new(&cwd)));
            if !bundles.is_empty() {
                // un .danpista: la interfaz lo trae a la biblioteca
                open::open_bundles(app, bundles);
            } else if files.is_empty() {
                tray::show_main(app);
            } else {
                open::play(app, files);
            }
        }))
        .plugin(logs())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                // La ventanita se coloca sola junto al icono: recordar donde
                // estuvo la ultima vez la pondria en el sitio equivocado.
                .with_denylist(&[tray::MINI])
                // Tamaño y sitio si, pero no si estaba abierta: la app abre
                // su ventana y nada mas. Recordandolo, la proyeccion que se
                // quedo abierta volvia a salir al arrancar, y la ventana
                // principal cerrada a la bandeja arrancaba escondida.
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all() - tauri_plugin_window_state::StateFlags::VISIBLE,
                )
                .build(),
        );
    #[cfg(not(target_os = "linux"))]
    {
        builder = builder.plugin(tauri_plugin_positioner::init());
    }

    let app = builder
        .manage(tray::Tray::new())
        .manage(lazy_window::Creating::default())
        .manage(record::Recording::default())
        .setup(|app| {
            setup(app);
            Ok(())
        })
        // danplay://cover/<id>
        .register_asynchronous_uri_scheme_protocol("danplay", protocol::handle)
        .invoke_handler(tauri::generate_handler![
            core::api,
            core::api_read,
            core::core_ready,
            queue::commands::set_queue,
            queue::commands::queue_next,
            queue::commands::queue_previous,
            queue::commands::queue_jump,
            queue::commands::set_repeat,
            queue::commands::set_shuffle,
            queue::commands::toggle_pause,
            queue::commands::stop,
            queue::commands::seek,
            queue::commands::set_volume,
            queue::commands::set_speed,
            queue::commands::set_loop,
            queue::commands::set_routing,
            queue::commands::set_output,
            queue::commands::output_devices,
            queue::commands::set_cues,
            record::record_start,
            record::record_level,
            record::record_stop,
            record::preview_clip,
            record::preview_stop,
            queue::commands::set_pitch,
            queue::commands::set_formants,
            queue::commands::set_metronome,
            queue::commands::set_stems,
            queue::commands::set_crossfade,
            queue::commands::analyze_beats,
            queue::commands::set_beat_grid,
            queue::commands::playback_state,
            queue::commands::queue_items,
            tray::show_window,
            tray::hide_mini,
            tray::toggle_mini,
            tray::tray_available,
            tray::show_projection,
            tray::hide_projection,
            tray::quit_app,
            associate::default_player,
            associate::make_default_player,
            reveal::reveal_in_folder,
            reveal::open_in_browser,
            reveal::open_html,
            share::share_targets,
            dependencies::sound_bridge,
            open::take_opened_bundles,
            share::send_to_telegram,
            shape::set_window_shape,
            shape::window_shape,
            shape::set_window_on_top,
            ui_scale::ui_scale,
            ui_scale::set_ui_scale,
            open::open_in_background,
            open::set_open_in_background,
            ytlogin::youtube_sign_in,
            ytlogin::youtube_sign_out,
        ])
        .build(tauri::generate_context!());
    let app = match app {
        Ok(app) => app,
        Err(e) => {
            log::error!("no se pudo arrancar DanPlay: {e}");
            std::process::exit(1);
        }
    };
    app.run(|app, event| match event {
        // `code: None` es «se cerro la ultima ventana». Salir desde la
        // bandeja llega con `Some(0)` y ese si termina.
        tauri::RunEvent::ExitRequested { api, code: None, .. } if tray::available(app) => {
            api.prevent_exit();
        }
        // Solo aqui se para el nucleo. Antes tambien se hacia al pedir la
        // salida, y con `prevent_exit` eso dejaria la aplicacion viva pero
        // sin nucleo.
        tauri::RunEvent::Exit => {
            // la sesion de la cola se guarda aparte: que lo ultimo este en el
            // disco antes de irse
            if let Some(playback) = app.try_state::<queue::Playback>() {
                playback.flush_session();
            }
            if let Some(core) = app.try_state::<core::Core>() {
                core.stop();
            }
        }
        // macOS: pulsar el icono del Dock con la ventana escondida.
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => tray::show_main(app),
        _ => {}
    });
}

/// Los registros (llevan rutas de la biblioteca y enlaces de YouTube) y los
/// datos del WebView, solo para su dueño: `tauri-plugin-log` los crea con la
/// umask del sistema, y quedaban en 664 dentro de carpetas en 775, a la vista
/// de cualquier otro usuario del equipo. Los registros que ya hay, en 0600.
fn keep_private(dirs: &[std::path::PathBuf]) {
    for dir in dirs {
        let _ = server::private_dir(dir);
        #[cfg(unix)]
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            use std::os::unix::fs::PermissionsExt;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let log = name.starts_with("danplay") && name.ends_with(".log");
            if log && entry.file_type().is_ok_and(|t| t.is_file()) {
                let _ = std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(0o600));
            }
        }
    }
}

fn setup(app: &tauri::App) {
    let handle = app.handle().clone();
    keep_private(
        &[app.path().app_log_dir(), app.path().app_data_dir()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>(),
    );

    // Aqui ya no hay duda de que somos la instancia buena: el plugin de
    // instancia unica corta el arranque antes de llegar a `setup`.
    let core = core::Core::start();
    let address = core.address.clone();
    app.manage(core);

    // La cola vive en Rust: con la ventana escondida, los temporizadores del
    // WebView se ralentizan y la musica se quedaba parada entre canciones.
    app.manage(queue::Playback::new(handle.clone(), address));
    app.manage(open::OpenedBundles::default());
    tray::install(&handle);
    media::install(&handle);
    core::watch(handle.clone());

    // en segundo plano para no retrasar la ventana
    std::thread::spawn(dependencies::ensure);
    associate::tidy_launchers();

    // «Abrir con DanPlay» sobre la aplicacion cerrada: las canciones vienen
    // en la linea de ordenes. `play` ya espera al nucleo por su cuenta, asi
    // que esto no retrasa el arranque. Tal cual las da el sistema: un nombre
    // que no sea UTF-8 no puede impedir que la app arranque.
    // Un .danpista abierto con la app cerrada: queda apuntado, y la ventana
    // lo recoge al montarse (`take_opened_bundles`).
    open::open_bundles(&handle, open::bundles_in(std::env::args_os().skip(1), None));
    let files = open::files_in(std::env::args_os().skip(1), None);
    // La ventana principal nace escondida (tauri.conf.json) y se enseña aqui,
    // salvo si se abrio con canciones y lo abierto suena sin ventana: entonces
    // la decide `open::play` cuando ya sabe si hay bandeja.
    open::load_background(&handle);
    if files.is_empty() || !open::in_background() {
        tray::show_main(&handle);
    } else {
        // macOS: sin ventana, tampoco un icono en el Dock que no abre nada
        tray::dock(&handle, false);
    }
    if files.is_empty() {
        // Sin canciones que abrir, se vuelve a donde se dejo: la misma lista
        // y la misma cancion, pero en silencio. Si se abrio CON una cancion
        // no se restaura nada, que para eso la has abierto.
        if let Some(session) = queue::last_session(&handle) {
            app.state::<queue::Playback>().send(queue::Command::Restore(session));
        }
    } else {
        open::play(&handle, files);
    }

    // La ventanita y la proyeccion no se crean aqui: la primera vez que se
    // abren (ver lazy_window.rs y tray). Con la app recien abierta, WebKit
    // tiene la pagina de la ventana principal y nada mas.

    // Cerrar la ventana la esconde; se sale desde la bandeja.
    if let Some(main) = app.get_webview_window("main") {
        // el zoom de la interfaz, el que toca a la ventana tal como abre y
        // con cada cambio de tamaño o de pantalla (ver ui_scale.rs)
        ui_scale::start(&handle);
        let resized = main.clone();
        main.on_window_event(move |event| {
            if matches!(
                event,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
            ) {
                ui_scale::apply(&resized);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Sin bandeja se cierra de verdad: dejar la aplicacion viva y
                // sin nada visible seria dejarla sin forma de volver a verla
                // ni de salir.
                if !tray::available(&handle) {
                    return;
                }
                api.prevent_close();
                if let Some(window) = handle.get_webview_window("main") {
                    let _ = window.hide();
                }
                tray::hide_popup(&handle);
                // en macOS, esconderla no la quita del Dock
                tray::dock(&handle, false);
                first_time_notice(&handle);
            }
        });
    }
}

/// «DanPlay sigue en la bandeja». Una sola vez en la vida, no en cada cierre.
fn first_time_notice(app: &tauri::AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    let Ok(dir) = app.path().app_config_dir() else {
        return;
    };
    let mark = dir.join("tray-notice");
    // la marca de antes tenia nombre en español: cuenta igual
    let old = dir.join("aviso-bandeja");
    if !mark.exists() && old.exists() {
        let _ = std::fs::rename(&old, &mark);
    }
    if mark.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&mark, b"");
    let _ = app
        .notification()
        .builder()
        .title("DanPlay sigue sonando")
        .body("Se ha quedado en la bandeja del sistema. Para cerrarlo del todo, pulsa el icono con el boton derecho y elige Salir.")
        .show();
}

#[cfg(test)]
mod tests {
    /// Con los permisos por ventana activos, un comando que no este en
    /// `build.rs` no lo puede llamar nadie, y uno que no este en el grupo de
    /// la ventana principal, ella tampoco. Se comprueba aqui en vez de
    /// descubrirlo con la app abierta.
    #[test]
    fn every_command_has_its_permission() {
        let main = include_str!("main.rs");
        let build = include_str!("../build.rs");
        let sets = include_str!("../permissions/windows.toml");
        let handler = main
            .split("generate_handler![")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .expect("main.rs tiene su generate_handler!");
        let commands: Vec<&str> = handler
            .split(',')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .filter_map(|c| c.rsplit("::").next())
            .collect();
        assert!(commands.len() > 30, "se leyeron {} comandos", commands.len());
        for command in &commands {
            assert!(
                build.contains(&format!("\"{command}\",")),
                "{command} no esta en build.rs"
            );
            let permission = format!("\"allow-{}\"", command.replace('_', "-"));
            assert!(
                sets.contains(&permission),
                "{command} no esta en permissions/windows.toml"
            );
        }
        let declared = build
            .lines()
            .filter(|l| l.trim_start().starts_with('"') && l.trim_end().ends_with("\","))
            .count();
        assert_eq!(declared, commands.len(), "build.rs declara comandos que no existen");
    }

    /// La carpeta de registros y los registros que ya hay quedan solo para su
    /// dueño; lo demás de la carpeta, como estaba.
    #[cfg(unix)]
    #[test]
    fn the_logs_are_only_for_their_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("danplay-registros-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let logs = dir.join("logs");
        std::fs::create_dir_all(&logs).expect("carpeta");
        let set = |p: &std::path::Path, mode: u32| {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).expect("modo");
        };
        set(&logs, 0o775);
        for name in ["danplay.log", "danplay_2026-11-22_10-00-00.log", "otro.txt"] {
            std::fs::write(logs.join(name), "x").expect("archivo");
            set(&logs.join(name), 0o664);
        }
        super::keep_private(std::slice::from_ref(&logs));
        let mode = |p: &std::path::Path| std::fs::metadata(p).expect("modo").permissions().mode() & 0o777;
        assert_eq!(mode(&logs), 0o700);
        assert_eq!(mode(&logs.join("danplay.log")), 0o600);
        assert_eq!(mode(&logs.join("danplay_2026-11-22_10-00-00.log")), 0o600);
        assert_eq!(mode(&logs.join("otro.txt")), 0o664);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// El ruido de las bibliotecas no entra al registro; sus errores y todo
    /// lo de DanPlay, sí.
    #[test]
    fn the_log_keeps_what_matters() {
        use log::Level::{Error, Info, Warn};
        assert!(!super::worth_logging("lofty::mpeg::properties", Warn));
        assert!(!super::worth_logging("symphonia_bundle_mp3::layer3", Warn));
        assert!(!super::worth_logging("symphonia_bundle_mp3::demuxer", Info));
        assert!(super::worth_logging("symphonia_core::formats::probe", Error));
        assert!(super::worth_logging("lofty::id3", Error));
        assert!(super::worth_logging("danplay_app::core", Info));
        assert!(super::worth_logging("server::startup", Warn));
    }
}
