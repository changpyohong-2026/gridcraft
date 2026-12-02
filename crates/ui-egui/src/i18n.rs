//! Interface language (local): English (the source) or Korean.
//!
//! Only interface chrome is translated, at display time: command ids, ribbon tab ids, dialog
//! names, engine labels and workbook text stay English/unchanged. Untranslated text falls back to
//! English. The language is a preference (`UiState::language`, a code saved in `ui.json`); the
//! desktop app fills it from the system locale on first run, and the View tab / the
//! `view.language` command switch it.
//!
//! The catalog is `i18n/ko.tsv` (English TAB Korean, `\n` for a line break), embedded at build
//! time. `tr` also translates "Label (⌘X)" tooltips by their label and keeps "…"/":" endings.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Ko,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::En, Language::Ko];

    /// The language's own name, shown in the switcher.
    pub fn name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Ko => "한국어",
        }
    }

    /// The code saved in `ui.json` and taken by `view.language`.
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Ko => "ko",
        }
    }

    /// Parses a code or a locale tag (`ko`, `ko_KR.UTF-8`, `en-US`).
    pub fn parse(tag: &str) -> Option<Language> {
        match tag.trim().split(['-', '_', '.']).next()?.to_ascii_lowercase().as_str() {
            "en" => Some(Language::En),
            "ko" => Some(Language::Ko),
            _ => None,
        }
    }

    /// The system's interface language from the POSIX locale variables (`LC_ALL`, `LC_MESSAGES`,
    /// `LANG`, first non-empty wins; `LANGUAGE`'s first entry before them), English when unknown.
    pub fn system() -> Language {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Language::from_env(|k| std::env::var(k).ok())
        }
        #[cfg(target_arch = "wasm32")]
        {
            Language::En
        }
    }

    /// [`Language::system`] over a variable lookup: `LANGUAGE`'s first entry, then `LC_ALL`,
    /// `LC_MESSAGES`, `LANG` (empty, `C` and `POSIX` skipped); English when none parses.
    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Language {
        let first = |k: &str| get(k).filter(|v| !v.is_empty() && v != "C" && v != "POSIX");
        let tag = first("LANGUAGE")
            .and_then(|v| v.split(':').next().map(str::to_string))
            .or_else(|| first("LC_ALL"))
            .or_else(|| first("LC_MESSAGES"))
            .or_else(|| first("LANG"));
        tag.and_then(|t| Language::parse(&t)).unwrap_or_default()
    }
}

thread_local! {
    static CURRENT: Cell<Language> = const { Cell::new(Language::En) };
    static MISSES: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// Sets the language the interface draws in (the UI thread's; set once per frame).
pub fn set_current(l: Language) {
    CURRENT.with(|c| c.set(l));
}

pub fn current() -> Language {
    CURRENT.with(Cell::get)
}

fn korean() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| parse_tsv(include_str!("i18n/ko.tsv")))
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

fn parse_tsv(src: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for line in src.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if let Some((en, ko)) = line.split_once('\t')
            && !ko.is_empty()
        {
            m.insert(unescape(en), unescape(ko));
        }
    }
    m
}

/// The catalog entry for `text` in `lang`, exactly.
pub fn lookup(lang: Language, text: &str) -> Option<&'static str> {
    match lang {
        Language::En => None,
        Language::Ko => korean().get(text).map(String::as_str),
    }
}

/// Whether `inner` (the part in brackets at the end of a tooltip) is a keyboard shortcut.
fn is_shortcut(inner: &str) -> bool {
    inner.contains('⌘')
        || inner.contains('⌃')
        || inner.contains('⇧')
        || inner.contains('⌥')
        || inner.contains("Ctrl")
        || inner.contains('+')
        || (inner.starts_with('F') && inner.len() <= 3)
}

/// Translates `text` into `lang`, or `None` when the catalog has no entry for it.
pub fn translate(lang: Language, text: &str) -> Option<String> {
    if let Some(t) = lookup(lang, text) {
        return Some(t.to_string());
    }
    // "Label (⌘X)": translate the label, keep the shortcut.
    if let Some(head) = text.strip_suffix(')')
        && let Some((label, inner)) = head.rsplit_once(" (")
        && is_shortcut(inner)
    {
        return translate(lang, label).map(|t| format!("{t} ({inner})"));
    }
    // "Label…" / "Label:" (dialog openers and form labels): translate the label, keep the ending.
    for end in ["…", ":", "..."] {
        if let Some(label) = text.strip_suffix(end)
            && !label.is_empty()
            && let Some(t) = lookup(lang, label)
        {
            return Some(format!("{t}{end}"));
        }
    }
    None
}

/// Translates an interface label into the current language; untranslated text stays English
/// (and, in Korean, is recorded for [`misses`]).
pub fn tr(text: &str) -> String {
    platform_keys(&tr_raw(text))
}

/// Local: shortcut hints are written Mac-style in the source ("Save (⌘S)"); everywhere but macOS
/// the key is Ctrl, so the bracketed hint at the end of a label reads "Save (Ctrl+S)" there.
pub fn platform_keys(text: &str) -> String {
    if cfg!(target_os = "macos") {
        return text.to_string();
    }
    let Some(head) = text.strip_suffix(')') else { return text.to_string() };
    let Some((label, inner)) = head.rsplit_once(" (") else { return text.to_string() };
    let mac = inner.chars().any(|c| matches!(c, '⌘' | '⌃' | '⌥' | '⇧')) || inner.contains("Cmd+");
    if !is_shortcut(inner) || !mac {
        return text.to_string();
    }
    let keys = inner.replace("Cmd+", "Ctrl+").replace(['⌘', '⌃'], "Ctrl+").replace('⌥', "Alt+").replace('⇧', "Shift+");
    format!("{label} ({keys})")
}

fn tr_raw(text: &str) -> String {
    let lang = current();
    if lang == Language::En {
        return text.to_string();
    }
    match translate(lang, text) {
        Some(t) => t,
        None => {
            if text.chars().any(|c| c.is_ascii_alphabetic()) {
                MISSES.with(|m| {
                    let mut m = m.borrow_mut();
                    if m.len() < 10_000 {
                        m.insert(text.to_string());
                    }
                });
            }
            text.to_string()
        }
    }
}

/// Interface text drawn in a non-English language without a translation (this thread, so far).
pub fn misses() -> Vec<String> {
    MISSES.with(|m| m.borrow().iter().cloned().collect())
}

/// Number of entries in the Korean catalog.
pub fn korean_entries() -> usize {
    korean().len()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_hints_use_ctrl_off_macos() {
        if cfg!(target_os = "macos") {
            return;
        }
        assert_eq!(platform_keys("Save (⌘S)"), "Save (Ctrl+S)");
        assert_eq!(platform_keys("AutoSum (⌘⇧T)"), "AutoSum (Ctrl+Shift+T)");
        assert_eq!(platform_keys("Insert Function (⇧F3)"), "Insert Function (Shift+F3)");
        assert_eq!(platform_keys("Strikethrough (Cmd+5)"), "Strikethrough (Ctrl+5)");
        assert_eq!(platform_keys("AutoSum (Alt+=)"), "AutoSum (Alt+=)");
        assert_eq!(platform_keys("Total (A1)"), "Total (A1)");
    }

    #[test]
    fn parse_locale_tags() {
        assert_eq!(Language::parse("ko_KR.UTF-8"), Some(Language::Ko));
        assert_eq!(Language::parse("en-US"), Some(Language::En));
        assert_eq!(Language::parse("ko"), Some(Language::Ko));
        assert_eq!(Language::parse("fr_FR"), None);
    }

    #[test]
    fn system_language_from_locale_variables() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        assert_eq!(Language::from_env(env(&[("LANG", "ko_KR.UTF-8")])), Language::Ko);
        assert_eq!(Language::from_env(env(&[("LANGUAGE", "ko:en_US:en"), ("LANG", "en_US.UTF-8")])), Language::Ko);
        assert_eq!(Language::from_env(env(&[("LC_ALL", "en_US.UTF-8"), ("LANG", "ko_KR.UTF-8")])), Language::En);
        assert_eq!(Language::from_env(env(&[("LC_ALL", "C"), ("LANG", "ko_KR.UTF-8")])), Language::Ko);
        assert_eq!(Language::from_env(env(&[("LANG", "fr_FR.UTF-8")])), Language::En);
        assert_eq!(Language::from_env(env(&[])), Language::En);
    }

    #[test]
    fn korean_lookup_and_suffixes() {
        set_current(Language::Ko);
        assert_eq!(tr("Paste"), "붙여넣기");
        assert_eq!(tr("Paste (⌘V)"), if cfg!(target_os = "macos") { "붙여넣기 (⌘V)" } else { "붙여넣기 (Ctrl+V)" });
        assert_eq!(tr("Zoom…"), "확대/축소…");
        assert_eq!(tr("zzz unknown"), "zzz unknown");
        assert!(misses().contains(&"zzz unknown".to_string()));
        set_current(Language::En);
        assert_eq!(tr("Paste"), "Paste");
    }

    #[test]
    fn catalog_has_no_duplicate_or_empty_keys() {
        let src = include_str!("i18n/ko.tsv");
        let mut seen = std::collections::HashSet::new();
        for (n, line) in src.lines().enumerate() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let (en, ko) = line.split_once('\t').unwrap_or_else(|| panic!("line {}: no TAB", n + 1));
            assert!(!en.is_empty() && !ko.is_empty(), "line {}: empty column", n + 1);
            assert!(!ko.contains('\t'), "line {}: extra TAB", n + 1);
            assert!(seen.insert(en.to_string()), "line {}: duplicate key {en:?}", n + 1);
        }
    }
}
