//! The fonts installed on this computer (Linux: /usr/share/fonts and ~/.local/share/fonts;
//! Windows: C:\Windows\Fonts), found in the background so start-up stays quick.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

struct Db {
    db: fontdb::Database,
    families: Vec<String>,
}

static DB: OnceLock<Db> = OnceLock::new();

/// Fonts that don't come from the computer: the single-line font that ships with Kerf, plus
/// font files the user loaded (kept in Documents/Kerf/Fonts so they come back next time).
struct Extra {
    name: String,
    data: Arc<(Vec<u8>, u32)>,
    single_line: bool,
}
static EXTRA: OnceLock<Mutex<Vec<Extra>>> = OnceLock::new();

/// ZnikoSL-SVGinOT by gluk, SIL Open Font License 1.1 (fonts/OFL-ZnikoSL.txt), bundled unmodified.
const ZNIKO: &[u8] = include_bytes!("../fonts/ZnikoSL-SVGinOT-8.ttf");

/// Whether a font carries single-line (stroke-only) glyphs: an OpenType SVG table whose glyphs are
/// unfilled strokes. Those are drawn by a pen as one line per stroke instead of an outline.
pub fn has_single_line_glyphs(data: &[u8], index: u32) -> bool {
    let Ok(face) = ttf_parser::Face::parse(data, index) else { return false };
    if face.tables().svg.is_none() {
        return false;
    }
    ['A', 'a', 'o', '1'].iter().filter_map(|&c| face.glyph_index(c)).filter_map(|g| face.glyph_svg_image(g)).any(|svg| {
        let t = String::from_utf8_lossy(svg.data);
        t.contains("fill:none") || t.contains("fill=\"none\"")
    })
}

fn extras() -> &'static Mutex<Vec<Extra>> {
    EXTRA.get_or_init(|| {
        let mut v = vec![Extra { name: "ZnikoSL (single-line)".into(), data: Arc::new((ZNIKO.to_vec(), 0)), single_line: true }];
        // fonts the user loaded before
        if let Ok(dir) = std::fs::read_dir(user_font_dir()) {
            let mut paths: Vec<_> = dir.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if let Some(e) = read_extra(&p) {
                    if !v.iter().any(|x| x.name == e.name) {
                        v.push(e);
                    }
                }
            }
        }
        Mutex::new(v)
    })
}

/// Where loaded font files are kept.
pub fn user_font_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into());
    crate::app::renamed_dir(std::path::PathBuf::from(home).join("Documents"), "Kerf", "MatCraft").join("Fonts")
}

fn read_extra(path: &std::path::Path) -> Option<Extra> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    if !matches!(ext.as_str(), "ttf" | "otf") {
        return None;
    }
    let data = std::fs::read(path).ok()?;
    let face = ttf_parser::Face::parse(&data, 0).ok()?;
    let family = face
        .names()
        .into_iter()
        .filter(|n| n.name_id == ttf_parser::name_id::FAMILY && n.is_unicode())
        .find_map(|n| n.to_string())
        .unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
    let single_line = has_single_line_glyphs(&data, 0);
    let name = if single_line { format!("{family} (single-line)") } else { family };
    Some(Extra { name, data: Arc::new((data, 0)), single_line })
}

/// Add a font file the user picked: copied into the fonts folder so it's there next time.
/// Returns the name it appears under in the font list.
pub fn add_user_font(path: &std::path::Path) -> Result<String, String> {
    let e = read_extra(path).ok_or("That isn't a font file Kerf can read (TTF or OTF).")?;
    let dir = user_font_dir();
    std::fs::create_dir_all(&dir).map_err(|err| format!("Couldn't make the fonts folder: {err}"))?;
    if let Some(fname) = path.file_name() {
        let dest = dir.join(fname);
        if dest != path {
            std::fs::copy(path, &dest).map_err(|err| format!("Couldn't copy the font: {err}"))?;
        }
    }
    let name = e.name.clone();
    let mut v = extras().lock().unwrap();
    if !v.iter().any(|x| x.name == name) {
        v.push(e);
    }
    Ok(name)
}

/// Names of the bundled and loaded fonts (single-line ones first).
pub fn extra_names() -> Vec<String> {
    let v = extras().lock().unwrap();
    let mut names: Vec<(bool, String)> = v.iter().map(|e| (!e.single_line, e.name.clone())).collect();
    names.sort();
    names.into_iter().map(|(_, n)| n).collect()
}

/// Whether a font in the list draws single lines (a writing font for pens).
pub fn is_single_line(family: &str) -> bool {
    !family.is_empty() && extras().lock().unwrap().iter().any(|e| e.name == family && e.single_line)
}
static CACHE: OnceLock<Mutex<HashMap<(String, bool, bool), Arc<(Vec<u8>, u32)>>>> = OnceLock::new();

/// Start reading the computer's fonts in the background.
pub fn start_loading() {
    std::thread::spawn(|| {
        DB.get_or_init(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            // the font library that ships with Kerf (Google Fonts, each family with its licence)
            if let Some(dir) = library_dir() {
                db.load_fonts_dir(dir);
            }
            let mut families: Vec<String> =
                db.faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).collect();
            families.sort_by_key(|a| a.to_lowercase());
            families.dedup();
            Db { db, families }
        });
    });
}

/// Where the bundled font library is: a `fonts` folder next to the program (as installed), or the
/// development copy downloaded into `fonts/library` in the source tree.
pub fn library_dir() -> Option<std::path::PathBuf> {
    let installed = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("fonts")));
    let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts").join("library");
    [installed, Some(dev)].into_iter().flatten().find(|d| d.is_dir())
}

/// Font family names, or None while they're still being read.
pub fn families() -> Option<&'static [String]> {
    DB.get().map(|d| d.families.as_slice())
}

/// The bytes and face index of a family in the asked style; the built-in typeface when the family
/// is empty or not found.
pub fn font_data(family: &str, bold: bool, italic: bool) -> Arc<(Vec<u8>, u32)> {
    let builtin = || Arc::new((epaint_default_fonts::UBUNTU_LIGHT.to_vec(), 0u32));
    if family.is_empty() {
        return builtin();
    }
    if let Some(e) = extras().lock().unwrap().iter().find(|e| e.name == family) {
        return e.data.clone();
    }
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (family.to_string(), bold, italic);
    if let Some(v) = cache.lock().unwrap().get(&key) {
        return v.clone();
    }
    let Some(d) = DB.get() else { return builtin() };
    let q = fontdb::Query {
        families: &[fontdb::Family::Name(family)],
        weight: if bold { fontdb::Weight::BOLD } else { fontdb::Weight::NORMAL },
        stretch: fontdb::Stretch::Normal,
        style: if italic { fontdb::Style::Italic } else { fontdb::Style::Normal },
    };
    let found = d.db.query(&q).and_then(|id| d.db.with_face_data(id, |data, idx| (data.to_vec(), idx)));
    let v = match found {
        Some(x) => Arc::new(x),
        None => builtin(),
    };
    cache.lock().unwrap().insert(key, v.clone());
    v
}

/// Run `f` on a family's regular font bytes without keeping them (for previews in the font list,
/// which may visit thousands of fonts). None while fonts are still being read or when not found.
pub fn with_face<R>(family: &str, f: impl FnOnce(&[u8], u32) -> R) -> Option<R> {
    if family.is_empty() {
        return Some(f(epaint_default_fonts::UBUNTU_LIGHT, 0));
    }
    if let Some(e) = extras().lock().unwrap().iter().find(|e| e.name == family) {
        let d = e.data.clone();
        return Some(f(&d.0, d.1));
    }
    let d = DB.get()?;
    let q = fontdb::Query {
        families: &[fontdb::Family::Name(family)],
        weight: fontdb::Weight::NORMAL,
        stretch: fontdb::Stretch::Normal,
        style: fontdb::Style::Normal,
    };
    let id = d.db.query(&q)?;
    d.db.with_face_data(id, |data, idx| f(data, idx))
}

/// Whether the asked style exists as its own font file (otherwise it's made from the regular one).
pub fn has_style(family: &str, bold: bool, italic: bool) -> bool {
    let Some(d) = DB.get() else { return false };
    d.db.faces().any(|f| {
        f.families.iter().any(|(n, _)| n == family)
            && (f.weight.0 >= 600) == bold
            && (f.style != fontdb::Style::Normal) == italic
    })
}

#[cfg(test)]
mod tests {
    /// The shipped font library loads and has the Google Fonts families in it. Needs the library
    /// downloaded (fetch-fonts.ps1), so it only runs when asked: cargo test -- --ignored
    #[test]
    #[ignore]
    fn library_loads() {
        let dir = super::library_dir().expect("no font library: run fetch-fonts.ps1");
        let t = std::time::Instant::now();
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        println!("system: {} faces in {:?}", db.len(), t.elapsed());
        let t = std::time::Instant::now();
        db.load_fonts_dir(dir);
        let mut fams: Vec<String> = db.faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).collect();
        fams.sort();
        fams.dedup();
        println!("{} faces, {} families in {:?}", db.len(), fams.len(), t.elapsed());
        for want in ["Lobster", "Roboto", "Pacifico", "Open Sans"] {
            assert!(fams.iter().any(|f| f == want), "{want} missing");
        }
    }
}
