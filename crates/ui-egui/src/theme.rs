//! Design tokens and fonts.
//!
//! Colours are our own, tuned to read like a modern desktop spreadsheet. Fonts come from the
//! operating system at runtime (nothing bundled): the UI uses the platform UI font, cells use the
//! best available match for the workbook font (Calibri/Carlito/Aptos/Arial…) with egui's built-in
//! fonts as the last resort.

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub window: Color32,
    pub ribbon: Color32,
    pub ribbon_border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub accent_dark: Color32,
    pub accent_soft: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub separator: Color32,
    pub grid_bg: Color32,
    pub gridline: Color32,
    pub header_bg: Color32,
    pub header_text: Color32,
    pub header_line: Color32,
    pub header_sel_bg: Color32,
    pub header_sel_text: Color32,
    pub header_all_bg: Color32,
    pub sel_fill: Color32,
    pub sel_border: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub tab_bar: Color32,
    pub tab_active: Color32,
    pub status_bar: Color32,
    pub cell_text: Color32,
    pub menu_bg: Color32,
    pub shadow: Color32,
    pub danger: Color32,
}

impl Tokens {
    pub fn light() -> Tokens {
        Tokens {
            dark: false,
            window: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            ribbon: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            ribbon_border: Color32::from_rgb(0xE3, 0xE3, 0xE3),
            text: Color32::from_rgb(0x24, 0x24, 0x24),
            text_dim: Color32::from_rgb(0x61, 0x61, 0x61),
            text_disabled: Color32::from_rgb(0xB0, 0xB0, 0xB0),
            accent: Color32::from_rgb(0x10, 0x7C, 0x41),
            accent_dark: Color32::from_rgb(0x0B, 0x5E, 0x31),
            accent_soft: Color32::from_rgb(0xDF, 0xF1, 0xE6),
            hover: Color32::from_rgb(0xEB, 0xEB, 0xEB),
            pressed: Color32::from_rgb(0xDD, 0xDD, 0xDD),
            separator: Color32::from_rgb(0xE0, 0xE0, 0xE0),
            grid_bg: Color32::WHITE,
            gridline: Color32::from_rgb(0xE1, 0xE1, 0xE1),
            header_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
            header_text: Color32::from_rgb(0x42, 0x42, 0x42),
            header_line: Color32::from_rgb(0xD6, 0xD6, 0xD6),
            header_sel_bg: Color32::from_rgb(0xE1, 0xE1, 0xE1),
            header_sel_text: Color32::from_rgb(0x10, 0x7C, 0x41),
            header_all_bg: Color32::from_rgb(0xC8, 0xE6, 0xD3),
            sel_fill: Color32::from_rgba_unmultiplied(0x10, 0x7C, 0x41, 0x1C),
            sel_border: Color32::from_rgb(0x10, 0x7C, 0x41),
            input_bg: Color32::WHITE,
            input_border: Color32::from_rgb(0xD1, 0xD1, 0xD1),
            tab_bar: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            tab_active: Color32::WHITE,
            status_bar: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            cell_text: Color32::BLACK,
            menu_bg: Color32::WHITE,
            shadow: Color32::from_black_alpha(40),
            danger: Color32::from_rgb(0xC4, 0x2B, 0x1C),
        }
    }

    pub fn dark() -> Tokens {
        Tokens {
            dark: true,
            window: Color32::from_rgb(0x29, 0x29, 0x29),
            ribbon: Color32::from_rgb(0x33, 0x33, 0x33),
            ribbon_border: Color32::from_rgb(0x40, 0x40, 0x40),
            text: Color32::from_rgb(0xEE, 0xEE, 0xEE),
            text_dim: Color32::from_rgb(0xB0, 0xB0, 0xB0),
            text_disabled: Color32::from_rgb(0x70, 0x70, 0x70),
            accent: Color32::from_rgb(0x5C, 0xC5, 0x87),
            accent_dark: Color32::from_rgb(0x3F, 0xA8, 0x6C),
            accent_soft: Color32::from_rgb(0x23, 0x45, 0x31),
            hover: Color32::from_rgb(0x42, 0x42, 0x42),
            pressed: Color32::from_rgb(0x4D, 0x4D, 0x4D),
            separator: Color32::from_rgb(0x48, 0x48, 0x48),
            grid_bg: Color32::WHITE,
            gridline: Color32::from_rgb(0xE1, 0xE1, 0xE1),
            header_bg: Color32::from_rgb(0x30, 0x30, 0x30),
            header_text: Color32::from_rgb(0xCC, 0xCC, 0xCC),
            header_line: Color32::from_rgb(0x45, 0x45, 0x45),
            header_sel_bg: Color32::from_rgb(0x45, 0x45, 0x45),
            header_sel_text: Color32::from_rgb(0x5C, 0xC5, 0x87),
            header_all_bg: Color32::from_rgb(0x2E, 0x55, 0x3E),
            sel_fill: Color32::from_rgba_unmultiplied(0x10, 0x7C, 0x41, 0x24),
            sel_border: Color32::from_rgb(0x10, 0x7C, 0x41),
            input_bg: Color32::from_rgb(0x1F, 0x1F, 0x1F),
            input_border: Color32::from_rgb(0x50, 0x50, 0x50),
            tab_bar: Color32::from_rgb(0x29, 0x29, 0x29),
            tab_active: Color32::from_rgb(0x3A, 0x3A, 0x3A),
            status_bar: Color32::from_rgb(0x29, 0x29, 0x29),
            cell_text: Color32::BLACK,
            menu_bg: Color32::from_rgb(0x30, 0x30, 0x30),
            shadow: Color32::from_black_alpha(90),
            danger: Color32::from_rgb(0xF1, 0x70, 0x5F),
        }
    }

    pub fn get(ctx: &egui::Context) -> Tokens {
        if ctx.global_style().visuals.dark_mode { Tokens::dark() } else { Tokens::light() }
    }
}

pub const UI: &str = "ui";
pub const UI_BOLD: &str = "ui-bold";
pub const CELL: &str = "cell";
pub const CELL_BOLD: &str = "cell-bold";
pub const CELL_ITALIC: &str = "cell-italic";
pub const CELL_BOLD_ITALIC: &str = "cell-bold-italic";
pub const SERIF: &str = "serif";
pub const MONO: &str = "mono";

pub fn ui_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(UI.into()))
}
pub fn ui_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(UI_BOLD.into()))
}

/// Fonts the user installed in their own font folders (`~/.local/share/fonts`, `~/.fonts`),
/// as (family name, file), read once at runtime and never embedded. Cells whose font name is one
/// of these families draw in that face; the font menu lists them after the built-in names.
pub fn user_doc_fonts() -> &'static [(String, std::path::PathBuf)] {
    static FONTS: std::sync::OnceLock<Vec<(String, std::path::PathBuf)>> = std::sync::OnceLock::new();
    FONTS.get_or_init(scan_user_doc_fonts)
}

#[cfg(not(target_arch = "wasm32"))]
fn scan_user_doc_fonts() -> Vec<(String, std::path::PathBuf)> {
    use skrifa::MetadataProvider as _;
    let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else {
        return Vec::new();
    };
    let mut out: Vec<(String, std::path::PathBuf)> = Vec::new();
    let mut stack = vec![home.join(".local/share/fonts"), home.join(".fonts")];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let ext = p.extension().and_then(|x| x.to_str()).map(str::to_ascii_lowercase);
            if !matches!(ext.as_deref(), Some("ttf" | "otf")) {
                continue;
            }
            seen += 1;
            if seen > 500 || std::fs::metadata(&p).map_or(true, |m| m.len() > 32 << 20) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&p) else { continue };
            let Ok(font) = skrifa::FontRef::new(&bytes) else { continue };
            let names = font.localized_strings(skrifa::string::StringId::FAMILY_NAME);
            let Some(family) = names.english_or_first().map(|s| s.to_string()) else { continue };
            if !out.iter().any(|(f, _)| f.eq_ignore_ascii_case(&family)) {
                out.push((family, p));
            }
        }
    }
    out.sort_by_key(|(f, _)| f.to_lowercase());
    out
}

#[cfg(target_arch = "wasm32")]
fn scan_user_doc_fonts() -> Vec<(String, std::path::PathBuf)> {
    Vec::new()
}

fn user_doc_key(family: &str) -> String {
    format!("doc:{family}")
}

/// The font family to use for a cell font name and weight.
pub fn cell_family(name: &str, bold: bool, italic: bool) -> FontFamily {
    if let Some((f, _)) = user_doc_fonts().iter().find(|(f, _)| f.eq_ignore_ascii_case(name)) {
        return FontFamily::Name(user_doc_key(f).into());
    }
    let lower = name.to_ascii_lowercase();
    if lower.contains("courier") || lower.contains("mono") || lower.contains("consolas") {
        return FontFamily::Name(MONO.into());
    }
    if lower.contains("times")
        || lower.contains("georgia")
        || lower.contains("cambria")
        || lower.contains("serif") && !lower.contains("sans")
        || lower.contains("garamond")
    {
        return FontFamily::Name(SERIF.into());
    }
    FontFamily::Name(
        match (bold, italic) {
            (true, true) => CELL_BOLD_ITALIC,
            (true, false) => CELL_BOLD,
            (false, true) => CELL_ITALIC,
            (false, false) => CELL,
        }
        .into(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn try_load(paths: &[(&str, u32)]) -> Option<FontData> {
    for (p, index) in paths {
        if let Ok(bytes) = std::fs::read(p) {
            let mut fd = FontData::from_owned(bytes);
            fd.index = *index;
            return Some(fd);
        }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn try_load(_paths: &[(&str, u32)]) -> Option<FontData> {
    None
}

fn home_fonts(file: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    format!("{home}/Library/Fonts/{file}")
}

/// Candidate font files per role, in preference order.
fn candidates(role: &str) -> Vec<(String, u32)> {
    let mac_sys = "/System/Library/Fonts";
    let mac_sup = "/System/Library/Fonts/Supplemental";
    let win = std::env::var("WINDIR").map(|w| format!("{w}\\Fonts")).unwrap_or_else(|_| "C:\\Windows\\Fonts".into());
    let lin = ["/usr/share/fonts/truetype", "/usr/share/fonts", "/usr/local/share/fonts", "/usr/share/fonts/TTF"];
    let mut v: Vec<(String, u32)> = Vec::new();
    let mut add = |s: String, i: u32| v.push((s, i));
    match role {
        "ui" => {
            add(format!("{mac_sys}/SFNS.ttf"), 0);
            add(format!("{mac_sys}/HelveticaNeue.ttc"), 0);
            add(format!("{win}\\segoeui.ttf"), 0);
            for d in lin {
                add(format!("{d}/cantarell/Cantarell-Regular.otf"), 0);
                add(format!("{d}/noto/NotoSans-Regular.ttf"), 0);
                add(format!("{d}/dejavu/DejaVuSans.ttf"), 0);
                add(format!("{d}/liberation/LiberationSans-Regular.ttf"), 0);
            }
        }
        "ui-bold" => {
            add(format!("{mac_sys}/HelveticaNeue.ttc"), 1);
            add(format!("{win}\\segoeuib.ttf"), 0);
            for d in lin {
                add(format!("{d}/noto/NotoSans-Bold.ttf"), 0);
                add(format!("{d}/dejavu/DejaVuSans-Bold.ttf"), 0);
                add(format!("{d}/liberation/LiberationSans-Bold.ttf"), 0);
            }
        }
        "cell" | "cell-bold" | "cell-italic" | "cell-bold-italic" => {
            let (carlito, calibri_win, calibri_mac, arial_mac, arial_win, lib, dejavu) = match role {
                "cell" => {
                    ("Carlito-Regular.ttf", "calibri.ttf", "Calibri.ttf", "Arial.ttf", "arial.ttf", "LiberationSans-Regular.ttf", "DejaVuSans.ttf")
                }
                "cell-bold" => (
                    "Carlito-Bold.ttf",
                    "calibrib.ttf",
                    "Calibri Bold.ttf",
                    "Arial Bold.ttf",
                    "arialbd.ttf",
                    "LiberationSans-Bold.ttf",
                    "DejaVuSans-Bold.ttf",
                ),
                "cell-italic" => (
                    "Carlito-Italic.ttf",
                    "calibrii.ttf",
                    "Calibri Italic.ttf",
                    "Arial Italic.ttf",
                    "ariali.ttf",
                    "LiberationSans-Italic.ttf",
                    "DejaVuSans-Oblique.ttf",
                ),
                _ => (
                    "Carlito-BoldItalic.ttf",
                    "calibriz.ttf",
                    "Calibri Bold Italic.ttf",
                    "Arial Bold Italic.ttf",
                    "arialbi.ttf",
                    "LiberationSans-BoldItalic.ttf",
                    "DejaVuSans-BoldOblique.ttf",
                ),
            };
            // Calibri if the user has it installed system-wide (never from an Office bundle).
            add(format!("/Library/Fonts/{calibri_mac}"), 0);
            add(home_fonts(calibri_mac), 0);
            add(format!("{win}\\{calibri_win}"), 0);
            for d in lin {
                add(format!("{d}/crosextra/{carlito}"), 0);
                add(format!("{d}/carlito/{carlito}"), 0);
            }
            add(home_fonts(carlito), 0);
            add(format!("{mac_sup}/{arial_mac}"), 0);
            add(format!("{win}\\{arial_win}"), 0);
            for d in lin {
                add(format!("{d}/liberation/{lib}"), 0);
                add(format!("{d}/dejavu/{dejavu}"), 0);
            }
        }
        "serif" => {
            add(format!("{mac_sup}/Times New Roman.ttf"), 0);
            add(format!("{win}\\times.ttf"), 0);
            for d in lin {
                add(format!("{d}/liberation/LiberationSerif-Regular.ttf"), 0);
                add(format!("{d}/dejavu/DejaVuSerif.ttf"), 0);
            }
        }
        "mono" => {
            add(format!("{mac_sys}/SFNSMono.ttf"), 0);
            add(format!("{mac_sys}/Menlo.ttc"), 0);
            add(format!("{win}\\consola.ttf"), 0);
            for d in lin {
                add(format!("{d}/dejavu/DejaVuSansMono.ttf"), 0);
            }
        }
        _ => {}
    }
    v
}

/// Builds the font set from system fonts (with egui's defaults as fallback).
pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let base_prop: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let base_mono: Vec<String> = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    for role in [UI, UI_BOLD, CELL, CELL_BOLD, CELL_ITALIC, CELL_BOLD_ITALIC, SERIF, MONO] {
        let paths = candidates(role);
        let refs: Vec<(&str, u32)> = paths.iter().map(|(p, i)| (p.as_str(), *i)).collect();
        let mut chain: Vec<String> = Vec::new();
        if let Some(fd) = try_load(&refs) {
            let key = format!("sys-{role}");
            fonts.font_data.insert(key.clone(), Arc::new(fd));
            chain.push(key);
        } else if role == UI_BOLD {
            chain.push(format!("sys-{UI}"));
        } else if role.starts_with("cell-") {
            chain.push(format!("sys-{CELL}"));
        }
        chain.extend(if role == MONO { base_mono.clone() } else { base_prop.clone() });
        chain.retain(|k| fonts.font_data.contains_key(k));
        fonts.families.insert(FontFamily::Name(role.into()), chain);
    }
    // Default proportional text in widgets uses the UI font.
    if let Some(ui) = fonts.families.get(&FontFamily::Name(UI.into())).cloned() {
        fonts.families.insert(FontFamily::Proportional, ui);
    }
    // The user's installed fonts, one named family each (their face first, then the UI chain).
    let base: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (family, path) in user_doc_fonts() {
        let key = user_doc_key(family);
        let Ok(bytes) = std::fs::read(path) else {
            // Keep the family defined so a cell naming it never refers to a missing family.
            fonts.families.insert(FontFamily::Name(key.into()), base.clone());
            continue;
        };
        fonts.font_data.insert(key.clone(), Arc::new(FontData::from_owned(bytes)));
        let mut chain = vec![key.clone()];
        chain.extend(base.iter().cloned());
        fonts.families.insert(FontFamily::Name(key.into()), chain);
    }
    apply_user_fonts(
        &mut fonts,
        &[("regular", FontFamily::Proportional), ("regular", FontFamily::Name(UI.into())), ("bold", FontFamily::Name(UI_BOLD.into()))],
    );
    append_hangul_fallback(&mut fonts);
    fonts
}

/// Name of the Hangul fallback face in the font definitions.
pub const HANGUL_FONT: &str = "hangul-fallback";

/// Families, most wanted first, for the Hangul fallback face inside a font collection.
const HANGUL_FAMILIES: &[&str] = &["Noto Sans CJK KR", "Noto Sans KR", "Source Han Sans KR", "Malgun Gothic", "Apple SD Gothic Neo", "NanumGothic"];

/// Font files that may hold a Korean face, in order: the user's `fallback.{ttc,otf,ttf}` in
/// `craft-ui-fonts` (the same convention as the sibling Crafting Apps), the usual install
/// locations of Noto Sans CJK and the platform Korean faces, then what fontconfig reports.
#[cfg(not(target_arch = "wasm32"))]
fn hangul_candidates() -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = Vec::new();
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    if let Some(base) = config {
        for ext in ["ttc", "otf", "ttf"] {
            out.push(base.join("craft-ui-fonts").join(format!("fallback.{ext}")));
        }
    }
    for p in [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/OTF/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKkr-Regular.otf",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "C:\\Windows\\Fonts\\malgun.ttf",
    ] {
        out.push(p.into());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Ok(o) = std::process::Command::new("fc-match").args(["-f", "%{file}", "Noto Sans CJK KR:lang=ko"]).output()
        && o.status.success()
        && let Ok(p) = String::from_utf8(o.stdout)
        && !p.trim().is_empty()
    {
        out.push(p.trim().into());
    }
    out
}

/// The face in `bytes` (a single font or a collection) to use for Hangul: the first face whose
/// family is in [`HANGUL_FAMILIES`] (in that order), else the first face that maps '한' (U+D55C).
/// Returns (face index, family name).
fn pick_hangul_face(bytes: &[u8]) -> Option<(u32, String)> {
    use skrifa::MetadataProvider as _;
    let file = skrifa::raw::FileRef::new(bytes).ok()?;
    let mut faces: Vec<(u32, String)> = Vec::new();
    for (i, font) in file.fonts().enumerate() {
        let Ok(font) = font else { continue };
        if font.charmap().map('\u{D55C}').is_none() {
            continue;
        }
        let family = font.localized_strings(skrifa::string::StringId::FAMILY_NAME).english_or_first().map(|s| s.to_string()).unwrap_or_default();
        faces.push((u32::try_from(i).ok()?, family));
    }
    HANGUL_FAMILIES.iter().find_map(|want| faces.iter().find(|(_, f)| f.eq_ignore_ascii_case(want)).cloned()).or_else(|| faces.first().cloned())
}

/// The Hangul fallback face (font data with its face index, file, family), found once per
/// process; `None` when no candidate font has Hangul. Read from the system at runtime, never
/// embedded. `CRAFT_HANGUL_FONT=0` turns it off.
pub fn hangul_font() -> Option<&'static (Arc<FontData>, std::path::PathBuf, String)> {
    static FOUND: std::sync::OnceLock<Option<(Arc<FontData>, std::path::PathBuf, String)>> = std::sync::OnceLock::new();
    FOUND.get_or_init(find_hangul_font).as_ref()
}

#[cfg(not(target_arch = "wasm32"))]
fn find_hangul_font() -> Option<(Arc<FontData>, std::path::PathBuf, String)> {
    if std::env::var_os("CRAFT_HANGUL_FONT").is_some_and(|v| v == "0") {
        return None;
    }
    for path in hangul_candidates() {
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if !meta.is_file() || meta.len() > 64 << 20 {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let Some((index, family)) = pick_hangul_face(&bytes) else { continue };
        log::info!("Hangul fallback font: {} (face {index}, {family})", path.display());
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        return Some((Arc::new(data), path, family));
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn find_hangul_font() -> Option<(Arc<FontData>, std::path::PathBuf, String)> {
    None
}

/// Appends the Hangul fallback face to the end of every family, so interface labels and cell
/// text in Korean draw even when the faces in front of it (the user's interface fonts, Carlito,
/// egui's defaults) have no Hangul. Last in each chain: it only supplies glyphs the others lack.
fn append_hangul_fallback(fonts: &mut FontDefinitions) {
    let Some((data, _, _)) = hangul_font() else { return };
    fonts.font_data.insert(HANGUL_FONT.into(), data.clone());
    for chain in fonts.families.values_mut() {
        if !chain.iter().any(|k| k == HANGUL_FONT) {
            chain.push(HANGUL_FONT.into());
        }
    }
}

/// Interface faces the user chose, read at runtime from `~/.config/craft-ui-fonts/` (or
/// `$XDG_CONFIG_HOME/craft-ui-fonts/`, shared by the Crafting Apps): `<slot>.ttf` for each
/// slot, each optional (symlinks work); never embedded. `CRAFT_UI_FONTS=0` turns them off.
/// Each face goes first in its families; the existing stack stays behind it for missing glyphs.
fn apply_user_fonts(fonts: &mut FontDefinitions, slots: &[(&str, FontFamily)]) {
    if std::env::var_os("CRAFT_UI_FONTS").is_some_and(|v| v == "0") {
        return;
    }
    let Some(base) = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))
    else {
        return;
    };
    let dir = base.join("craft-ui-fonts");
    for (slot, family) in slots {
        let path = dir.join(format!("{slot}.ttf"));
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if !meta.is_file() || meta.len() > 32 << 20 {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let name = format!("user-{slot}");
        if !fonts.font_data.contains_key(&name) {
            log::info!("interface font {slot}: {}", path.display());
            fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
        }
        fonts.families.entry(family.clone()).or_default().insert(0, name);
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let t = if dark { Tokens::dark() } else { Tokens::light() };
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.window;
    v.window_fill = t.menu_bg;
    v.extreme_bg_color = t.input_bg;
    v.selection.bg_fill = t.accent_soft;
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.hyperlink_color = t.accent;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = t.hover;
    v.widgets.active.weak_bg_fill = t.pressed;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, t.input_border);
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: t.shadow };
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        s.text_styles.insert(egui::TextStyle::Body, ui_font(13.0));
        s.text_styles.insert(egui::TextStyle::Button, ui_font(13.0));
        s.text_styles.insert(egui::TextStyle::Small, ui_font(11.0));
        s.text_styles.insert(egui::TextStyle::Heading, ui_bold(18.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::new(12.0, FontFamily::Name(MONO.into())));
    });
}

/// Model colour → egui colour.
pub fn color32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Every family (interface, cells, serif, mono, the user's installed fonts) draws Hangul when
    /// a Hangul face is installed. Skips (with a note) on machines without one.
    #[test]
    fn every_family_has_hangul_glyphs() {
        let Some((_, path, family)) = hangul_font() else {
            eprintln!("no Hangul font installed; skipping");
            return;
        };
        eprintln!("Hangul fallback: {} ({family})", path.display());
        let defs = font_definitions();
        let families: Vec<FontFamily> = defs.families.keys().cloned().collect();
        for fam in &families {
            assert_eq!(defs.families.get(fam).and_then(|c| c.last()).map(String::as_str), Some(HANGUL_FONT), "{fam:?} ends with the Hangul face");
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            out.textures_delta.clear();
        }
        for fam in families {
            let id = FontId::new(14.0, fam.clone());
            let missing: String = "한글셀가나다".chars().filter(|c| !ctx.fonts_mut(|f| f.has_glyph(&id, *c))).collect();
            assert!(missing.is_empty(), "{fam:?} misses {missing:?}");
        }
    }

    /// Negative control: without the appended face, the interface and cell families have no
    /// Hangul on this machine (the user's interface override fonts, Carlito/Liberation/DejaVu and
    /// egui's defaults lack it), so the fallback is what makes Korean draw.
    #[test]
    fn without_the_fallback_ui_and_cells_lack_hangul() {
        if hangul_font().is_none() {
            return;
        }
        let mut defs = font_definitions();
        for chain in defs.families.values_mut() {
            chain.retain(|k| k != HANGUL_FONT);
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            out.textures_delta.clear();
        }
        for fam in [UI, CELL] {
            let id = FontId::new(14.0, FontFamily::Name(fam.into()));
            let has = ctx.fonts_mut(|f| f.has_glyph(&id, '\u{D55C}'));
            eprintln!("{fam} without fallback has 한: {has}");
            assert!(!has, "{fam} would draw 한 without the fallback; the test no longer shows the fallback is needed");
        }
    }
}
