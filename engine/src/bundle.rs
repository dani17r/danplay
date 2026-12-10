//! Las pistas guardadas en el celular: importar un `.danpista` (el ZIP que
//! hace la PC, `library::bundle`) y saber cuales hay.
//!
//! Cada una vive en su carpeta dentro de la de la app:
//!
//! ```text
//! pistas/barak-mi-gozo-1a2b3c4d/
//!     pista.json      tal cual vino de la PC
//!     partes/*.ogg    cada parte
//!     portada.jpg     si la trae
//!     estudio.json    lo que se cambio en el celular (la mezcla, los tramos...)
//! ```
//!
//! La carpeta se llama por la cancion y un resumen de su archivo en la PC:
//! volver a importar la misma cancion la sustituye (con lo nuevo de la PC)
//! sin perder lo que se cambio en el celular.
//!
//! Del ZIP solo se saca lo que se espera, con nombres sencillos: nada de
//! rutas con `..` ni carpetas inventadas, y con un tope de tamaño, que el
//! archivo puede venir de cualquiera por WhatsApp.
use crate::role;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "pista.json";
pub const STUDY: &str = "estudio.json";
/// La version del formato que entiende esta app (la que escribe la PC,
/// `library::bundle::VERSION`).
pub const VERSION: u64 = 1;
/// Ni una cancion de veinte minutos con seis partes llega a esto.
const MAX_TOTAL: u64 = 1_500_000_000;
const MAX_MANIFEST: u64 = 20_000_000;
/// Lo que puede pesar una parte ya sacada (el tope de la PC al importar,
/// `library::bundle`): una pista de media hora en Vorbis no llega a 60 MB.
const MAX_PART: u64 = 400_000_000;
/// Lo que puede pesar la portada: se lee entera a memoria cada vez que la
/// lista la enseña, y una de 1,4 GB de ceros (1,5 MB dentro del ZIP) cerraba
/// la app en cada arranque.
pub const MAX_COVER: u64 = 12_000_000;
/// Lo mas largo que puede llamarse una parte: en letras (la PC corta el
/// nombre de una pista en 80 y le añade « (2)» si se repite) y en bytes (con
/// su extension tiene que caber en los 255 de un nombre de archivo).
const MAX_PART_NAME: usize = 100;
const MAX_PART_BYTES: usize = 240;

/// Lo que se enseña de una pista en la lista.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Summary {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
    pub key: String,
    pub bpm: f64,
    /// Los nombres de sus partes, en el orden del mezclador.
    pub parts: Vec<String>,
    pub click: bool,
    pub lyrics: bool,
    pub chords: bool,
    /// La portada, si la trae (ruta del archivo).
    pub cover: Option<String>,
    /// Cuando se importo (segundos desde 1970).
    pub imported: f64,
}

/// Una parte, lista para abrir.
#[derive(Debug, Clone)]
pub struct PartFile {
    pub source: String,
    pub name: String,
    pub path: PathBuf,
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn number(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// El manifiesto vale para esta app: es un .danpista, de una version que se
/// sabe leer, con partes de nombre sencillo.
pub fn check(manifest: &Value) -> Result<(), String> {
    if manifest.get("format").and_then(Value::as_str) != Some("danpista") {
        return Err("ese archivo no es una pista de DanPlay".into());
    }
    let version = manifest.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version > VERSION {
        return Err("esta pista es de una versión más nueva de DanPlay: actualiza la app".into());
    }
    let tracks = manifest
        .get("tracks")
        .and_then(Value::as_array)
        .filter(|t| !t.is_empty())
        .ok_or("la pista no trae ninguna parte")?;
    // el motor no suena más de estas, y un manifiesto con cientos de miles
    // (o la misma repetida) dejaba la lista parada en cada búsqueda
    if tracks.len() > crate::render::MAX_PARTS {
        return Err(format!(
            "la pista trae demasiadas partes ({}): como mucho, {}",
            tracks.len(),
            crate::render::MAX_PARTS
        ));
    }
    let mut seen = BTreeSet::new();
    for t in tracks {
        let file = text(t, "file");
        if !safe_part(&file) {
            return Err("la pista trae una parte con un nombre que no se entiende".into());
        }
        if !seen.insert(file) {
            return Err("la pista trae la misma parte dos veces".into());
        }
    }
    Ok(())
}

/// `partes/<nombre>.ogg` (o .mp3): un archivo dentro de `partes/` y nada mas.
///
/// El nombre es el de la pista en la PC, y la PC deja en el casi cualquier
/// cosa: «Keys (2)», «E.Gtr 1», «BGV's», «Pads & FX», tildes. Antes aqui solo
/// valian letras, numeros, espacios, «-» y «_», y hasta 64 bytes (una tilde
/// son dos): por una sola parte asi no se importaba la pista entera. Lo que
/// no puede llevar es lo que sacaria el archivo de su carpeta o no vale como
/// nombre: barras, «:», caracteres de control, ni un punto al principio (ni
/// «..» ni archivos ocultos). Es la misma regla que la de la PC
/// (`library::bundle::safe_part`).
fn safe_part(name: &str) -> bool {
    let Some(file) = name.strip_prefix("partes/") else {
        return false;
    };
    // en minusculas, como las escribe la PC: una .OGG no es de las suyas
    let Some(stem) = file
        .strip_suffix(".ogg")
        .or_else(|| file.strip_suffix(".mp3"))
    else {
        return false;
    };
    !stem.is_empty()
        && !stem.starts_with('.')
        && stem.len() <= MAX_PART_BYTES
        && stem.chars().count() <= MAX_PART_NAME
        && !stem
            .chars()
            .any(|c| c.is_control() || "\\/:*?\"<>|".contains(c))
}

/// Una guia hablada del .danpista: `guias/<nombre>.wav`, con un nombre de
/// los que pone la PC (nada de subir carpetas).
fn safe_guide(name: &str) -> bool {
    let Some(file) = name.strip_prefix("guias/") else {
        return false;
    };
    let Some(stem) = file.strip_suffix(".wav") else {
        return false;
    };
    !stem.is_empty()
        && stem.len() <= 80
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// La portada solo puede ser uno de estos dos archivos de la carpeta de la
/// pista. Vale al sacarla del ZIP y también al LEERLA: el `pista.json` se
/// guarda tal cual, y un `cover` con «..» o una ruta entera servía cualquier
/// archivo que la app pudiera leer.
pub fn safe_cover(name: &str) -> bool {
    matches!(name, "portada.jpg" | "portada.png")
}

/// El nombre de la carpeta: la cancion en minusculas y sin tildes, mas un
/// resumen del archivo de la PC (dos canciones que se llamen igual no se pisan;
/// la misma, si).
pub fn id_for(manifest: &Value) -> String {
    let song = manifest.get("song").cloned().unwrap_or(Value::Null);
    let (artist, title, file) = (
        text(&song, "artist"),
        text(&song, "title"),
        text(&song, "file"),
    );
    let name = if artist.is_empty() {
        title.clone()
    } else {
        format!("{artist} {title}")
    };
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
        if slug.len() >= 48 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    // FNV-1a: estable entre versiones y plataformas (el hash de std no lo es)
    let key = if file.is_empty() { name } else { file };
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    let slug = if slug.is_empty() { "pista" } else { slug };
    format!("{slug}-{:08x}", h as u32)
}

/// Importa el `.danpista` de `file` en `library`. Devuelve su resumen.
pub fn import(file: &Path, library: &Path) -> Result<Summary, String> {
    let f = fs::File::open(file).map_err(|e| format!("no se pudo abrir el archivo: {e}"))?;
    let mut zip = zip::ZipArchive::new(f)
        .map_err(|_| "ese archivo no es una pista de DanPlay (no es un ZIP)".to_string())?;
    let manifest: Value = {
        let entry = zip.by_name(MANIFEST).map_err(|_| {
            "ese archivo no es una pista de DanPlay (no trae pista.json)".to_string()
        })?;
        if entry.size() > MAX_MANIFEST {
            return Err("la pista trae un pista.json demasiado grande".into());
        }
        let mut raw = String::new();
        entry
            .take(MAX_MANIFEST)
            .read_to_string(&mut raw)
            .map_err(|e| format!("no se pudo leer pista.json: {e}"))?;
        serde_json::from_str(&raw).map_err(|_| "pista.json está roto".to_string())?
    };
    check(&manifest)?;
    let id = id_for(&manifest);
    fs::create_dir_all(library)
        .map_err(|e| format!("no se pudo crear la carpeta de pistas: {e}"))?;
    let work = library.join(format!(".importing-{id}"));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(work.join("partes"))
        .map_err(|e| format!("no se pudo preparar la pista: {e}"))?;
    let result = extract(&mut zip, &manifest, &work).and_then(|()| {
        let target = library.join(&id);
        // lo que se cambio en el celular sobrevive a la pista nueva, y lo que
        // no se toco llega con ella (`merged_study`); la pista anterior, que
        // se borra ahora, es la que dice que se toco
        if let Some(mine) = read_study(&target).filter(Value::is_object) {
            let before: Option<Value> = fs::read(target.join(MANIFEST))
                .ok()
                .and_then(|raw| serde_json::from_slice(&raw).ok());
            let before = before.as_ref().map(|m| &m["study"]);
            let _ = write_study(
                &work,
                &merged_study(&mine, before, &manifest["study"], &work),
            );
        }
        if target.exists() {
            fs::remove_dir_all(&target)
                .map_err(|e| format!("no se pudo sustituir la anterior: {e}"))?;
        }
        fs::rename(&work, &target).map_err(|e| format!("no se pudo guardar la pista: {e}"))?;
        summary(&target).ok_or_else(|| "la pista se guardó pero no se puede leer".to_string())
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&work);
    }
    result
}

/// Si dos valores del estudio dicen lo mismo, aunque no esten escritos igual.
/// La PC (`library::index::songs::clean_study`) y el estudio del celular
/// guardan las mismas claves con la misma forma, pero cada uno escribe a su
/// manera: `8.0` o `8`, un texto con o sin espacios al final, y lo que esta
/// vacio (`[]`, `{}`, `""`, `null`) o no esta.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    let blank = |v: Option<&Value>| match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Object(o)) => o.is_empty(),
        Some(_) => false,
    };
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() < 1e-6,
            _ => x == y,
        },
        (Some(Value::String(x)), Some(Value::String(y))) => x.trim() == y.trim(),
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Array(x)), Some(Value::Array(y))) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(Some(x), Some(y)))
        }
        (Some(Value::Object(x)), Some(Value::Object(y))) => {
            x.keys().chain(y.keys()).all(|k| same(x.get(k), y.get(k)))
        }
        _ => blank(a) && blank(b),
    }
}

/// El estudio por claves que se pueden comparar una a una: los tramos van en
/// `loop` (uno) o en `loops` (varios), que es una sola cosa escrita de dos
/// maneras; aqui, siempre en `loops`. Lo que no es un estudio, vacio.
fn folded(study: &Value) -> Map<String, Value> {
    let mut out = study.as_object().cloned().unwrap_or_default();
    let one = out.remove("loop");
    let many = matches!(out.get("loops"), Some(Value::Array(list)) if !list.is_empty());
    if !many {
        out.remove("loops");
        if let Some(one) = one.filter(|v| matches!(v, Value::Array(pair) if !pair.is_empty())) {
            out.insert("loops".into(), Value::Array(vec![one]));
        }
    }
    out
}

/// Lo que deshace `folded`: un solo tramo se guarda como `loop`, que es como
/// lo escriben la PC y el estudio.
fn unfolded(mut study: Map<String, Value>) -> Map<String, Value> {
    match study.remove("loops") {
        Some(Value::Array(mut list)) if list.len() == 1 => {
            study.insert("loop".into(), list.remove(0));
        }
        Some(other) => {
            study.insert("loops".into(), other);
        }
        None => {}
    }
    study
}

/// El estudio que queda al volver a importar una pista que ya estaba: lo del
/// celular (`mine`, su `estudio.json`), lo que traia la pista anterior
/// (`before`: su estudio, o `None` si ya no se puede leer) y lo que trae la
/// nueva (`new`), ya sacada en `folder`.
///
/// Clave a clave (la mezcla, los tramos, la velocidad, los marcadores, el
/// clic, las guias, las notas...): si lo del celular es lo que traia la pista
/// anterior, no se toco aqui y vale lo de la nueva; si es otra cosa, se cambio
/// aqui y se queda. Antes se quedaba el `estudio.json` entero, que se escribe
/// completo con cualquier gesto: tapaba para siempre lo que se rehiciera en la
/// PC (la guia automatica, los marcadores, el clic propio).
///
/// Y de las guias, solo las que tienen su archivo en la pista nueva: las de
/// antes se borran con ella y se quedaban mudas sin avisar. Si las del celular
/// se quedan cojas o en nada y la pista nueva trae las suyas, valen esas, con
/// sus carriles.
fn merged_study(mine: &Value, before: Option<&Value>, new: &Value, folder: &Path) -> Value {
    let (mine, new) = (folded(mine), folded(new));
    let before = before.map(folded);
    // sin la pista anterior no se sabe que se toco: todo lo del celular, como siempre
    let touched = |key: &str| {
        before
            .as_ref()
            .is_none_or(|before| !same(mine.get(key), before.get(key)))
    };
    let mut out = Map::new();
    let keys: BTreeSet<&String> = mine.keys().chain(new.keys()).collect();
    for key in keys {
        let from = if touched(key) { &mine } else { &new };
        if let Some(value) = from.get(key) {
            out.insert(key.clone(), value.clone());
        }
    }
    let alive = |cues: Option<&Value>| -> Vec<Value> {
        let has_file = |cue: &&Value| {
            cue.get("file")
                .and_then(Value::as_str)
                .is_some_and(|file| safe_guide(file) && folder.join(file).is_file())
        };
        cues.and_then(Value::as_array)
            .map_or_default(|list| list.iter().filter(has_file).cloned().collect())
    };
    let had = out
        .get("cues")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut cues = alive(out.get("cues"));
    if touched("cues") && (cues.len() < had || cues.is_empty()) {
        let theirs = alive(new.get("cues"));
        if !theirs.is_empty() {
            cues = theirs;
            match new.get("cueLanes") {
                Some(lanes) => out.insert("cueLanes".into(), lanes.clone()),
                None => out.remove("cueLanes"),
            };
        }
    }
    if cues.is_empty() {
        out.remove("cues");
    } else {
        out.insert("cues".into(), Value::Array(cues));
    }
    Value::Object(unfolded(out))
}

fn extract(
    zip: &mut zip::ZipArchive<fs::File>,
    manifest: &Value,
    work: &Path,
) -> Result<(), String> {
    let mut wanted: Vec<String> = manifest["tracks"]
        .as_array()
        .map_or_default(|t| t.iter().map(|t| text(t, "file")).collect());
    let cover = text(manifest, "cover");
    if safe_cover(&cover) {
        wanted.push(cover);
    }
    // las guias habladas (desde 1.28): las que tengan un nombre de los suyos
    let guides: Vec<String> = manifest["guides"].as_array().map_or_default(|g| {
        g.iter()
            .filter_map(Value::as_str)
            .filter(|n| safe_guide(n))
            .map(str::to_string)
            .collect()
    });
    if !guides.is_empty() {
        fs::create_dir_all(work.join("guias"))
            .map_err(|e| format!("no se pudieron guardar las guías: {e}"))?;
    }
    wanted.extend(guides);
    let mut total = 0u64;
    for name in &wanted {
        let mut entry = match zip.by_name(name) {
            Ok(e) => e,
            // la portada y las guias pueden faltar
            Err(_) if safe_cover(name) || safe_guide(name) => continue,
            Err(_) => return Err(format!("a la pista le falta «{name}»")),
        };
        // una portada desmesurada no se trae (la pista, sí)
        if safe_cover(name) && entry.size() > MAX_COVER {
            continue;
        }
        if entry.size() > MAX_PART {
            return Err(format!("«{name}» es demasiado grande"));
        }
        total += entry.size();
        if total > MAX_TOTAL {
            return Err("la pista es demasiado grande".into());
        }
        let mut out = fs::File::create(work.join(name))
            .map_err(|e| format!("no se pudo guardar «{name}»: {e}"))?;
        let mut limited = (&mut entry).take(MAX_PART);
        std::io::copy(&mut limited, &mut out)
            .map_err(|e| format!("no se pudo sacar «{name}»: {e}"))?;
        out.flush()
            .map_err(|e| format!("no se pudo guardar «{name}»: {e}"))?;
    }
    let raw = serde_json::to_vec(manifest).map_err(|e| e.to_string())?;
    fs::write(work.join(MANIFEST), raw)
        .map_err(|e| format!("no se pudo guardar pista.json: {e}"))?;
    Ok(())
}

/// El manifiesto de una pista ya importada.
pub fn manifest(folder: &Path) -> Option<Value> {
    let raw = fs::read(folder.join(MANIFEST)).ok()?;
    let v: Value = serde_json::from_slice(&raw).ok()?;
    check(&v).ok()?;
    Some(v)
}

/// Sus partes, en el orden del mezclador.
pub fn parts(folder: &Path) -> Result<Vec<PartFile>, String> {
    let m = manifest(folder).ok_or("esa pista ya no está o está rota")?;
    Ok(parts_in(folder, &m))
}

/// Las partes que dice el manifiesto `m` de la pista de `folder`, en el
/// orden del mezclador (sin volver a leerlo).
pub fn parts_in(folder: &Path, m: &Value) -> Vec<PartFile> {
    m["tracks"].as_array().map_or_default(|t| {
        t.iter()
            .map(|t| PartFile {
                source: text(t, "source"),
                name: text(t, "name"),
                path: folder.join(text(t, "file")),
            })
            .collect()
    })
}

/// El papel de cada parte, en el orden de `parts`: "click", "guide" o ""
/// (musica).
///
/// El que dice la PC en `role` (lo pone en el clic y en la guia de una
/// secuencia); y de la que no dice nada —las demas, y todas en los
/// `.danpista` de antes, que no lo traian—, el de su nombre o su fuente, como
/// hace la PC al abrir uno (`server::services::bundle`). Sin esto el «Click
/// Track» y la «Guide» de una secuencia eran dos partes mas: sonaban
/// mezclados con la musica.
pub fn roles(manifest: &Value) -> Vec<&'static str> {
    let of = |t: &Value| match t.get("role").and_then(Value::as_str) {
        Some(role::CLICK) => role::CLICK,
        Some(role::GUIDE) => role::GUIDE,
        // lo dice la PC, y no es ninguno de los dos
        Some(_) => "",
        None => match role::role_of(&text(t, "name")) {
            "" => role::role_of(&text(t, "source")),
            by_name => by_name,
        },
    };
    manifest["tracks"]
        .as_array()
        .map_or_default(|t| t.iter().map(of).collect())
}

pub fn summary(folder: &Path) -> Option<Summary> {
    let m = manifest(folder)?;
    let song = m.get("song").cloned().unwrap_or(Value::Null);
    let imported = fs::metadata(folder.join(MANIFEST))
        .and_then(|md| md.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64());
    let cover = text(&m, "cover");
    Some(Summary {
        id: folder.file_name()?.to_string_lossy().into_owned(),
        title: text(&song, "title"),
        artist: text(&song, "artist"),
        duration: number(&song, "duration"),
        key: text(&song, "key"),
        bpm: number(&song, "bpm"),
        parts: m["tracks"]
            .as_array()
            .map_or_default(|t| t.iter().map(|t| text(t, "name")).collect()),
        click: m.get("grid").is_some_and(|g| !g.is_null()),
        lyrics: !text(&m, "lyrics").is_empty() || !text(&m, "lyrics_synced").is_empty(),
        chords: m.get("chords").is_some_and(|c| !c.is_null()),
        cover: (safe_cover(&cover) && folder.join(&cover).is_file())
            .then(|| folder.join(&cover).to_string_lossy().into_owned()),
        imported,
    })
}

/// Las pistas de `library`, por titulo.
pub fn list(library: &Path) -> Vec<Summary> {
    let Ok(dir) = fs::read_dir(library) else {
        return Vec::new();
    };
    let mut out: Vec<Summary> = dir
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| summary(&e.path()))
        .collect();
    out.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.artist.cmp(&b.artist))
    });
    out
}

/// La carpeta de la pista `id` dentro de `library`, si el id es de los que
/// hace esta app (nada de rutas).
pub fn folder(library: &Path, id: &str) -> Option<PathBuf> {
    let ok = !id.is_empty()
        && id.len() <= 80
        && !id.starts_with('.')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    ok.then(|| library.join(id)).filter(|p| p.is_dir())
}

/// Lo que se cambio en el celular de esa pista (o nada).
pub fn read_study(folder: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(folder.join(STUDY)).ok()?).ok()
}

/// Lo que la app del celular guardaba con un nombre en español (`old`) pasa
/// a llamarse `path`, una sola vez: si ya existe `path`, no se toca nada.
pub fn legacy(path: &Path, old: &Path) {
    if !path.exists() && old.exists() {
        let _ = fs::rename(old, path);
    }
}

pub fn write_study(folder: &Path, study: &Value) -> Result<(), String> {
    let tmp = folder.join(".estudio.json.parte");
    fs::write(&tmp, serde_json::to_vec(study).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    fs::rename(&tmp, folder.join(STUDY)).map_err(|e| e.to_string())
}

pub fn remove(library: &Path, id: &str) -> Result<(), String> {
    let f = folder(library, id).ok_or("esa pista ya no está")?;
    fs::remove_dir_all(f).map_err(|e| format!("no se pudo borrar: {e}"))
}

#[cfg(test)]
mod tests;
