//! Local probe: renders the app headless in Korean, visits every ribbon tab, every dialog (and
//! each dialog tab) and every task pane, types Korean into cells through IME events, saves PNGs
//! and writes the interface text that was drawn without a Korean translation.
//! `cargo run --release -p gridcraft-ui-egui --example korean_probe -- <out_dir>`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use egui::{Event, ImeEvent, Key, Modifiers};
use gridcraft_ui_egui::SheetApp;
use gridcraft_ui_egui::i18n;
use serde_json::json;

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

type H = egui_kittest::Harness<'static, SheetApp>;

fn shot(h: &mut H, out: &str, name: &str) {
    h.run_steps(6);
    h.render().unwrap().save(format!("{out}/{name}.png")).unwrap();
}

fn ime(h: &mut H, events: Vec<Event>) {
    h.input_mut().events.extend(events);
    h.step();
}

fn preedit(t: &str) -> Event {
    Event::Ime(ImeEvent::Preedit { text: t.into(), active_range_chars: Some(0..t.chars().count()) })
}

fn enter() -> Vec<Event> {
    vec![
        Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
        Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
    ]
}

/// Types `syllables` into the active cell the way a 2-set Hangul input method sends them: each
/// syllable's jamo as growing preedits, then the commit together with the next syllable's first jamo.
fn type_hangul(h: &mut H, syllables: &[&[&str]]) {
    for (i, steps) in syllables.iter().enumerate() {
        for (k, p) in steps.iter().enumerate() {
            if k == 0 && i > 0 {
                continue; // sent with the previous commit
            }
            ime(h, vec![preedit(p)]);
        }
        let full = steps.last().copied().unwrap_or("");
        let mut ev = vec![Event::Ime(ImeEvent::Commit(full.into()))];
        if let Some(next) = syllables.get(i + 1).and_then(|s| s.first()) {
            ev.push(preedit(next));
        }
        ime(h, ev);
    }
    ime(h, enter());
    h.run_steps(2);
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut s = gridcraft_engine::Session::new();
    s.execute("file.new", json!({"sample": "sales"})).unwrap();
    let mut app = SheetApp::new(s, Default::default());
    app.ui.language = "ko".into();
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1440.0, 900.0))
        .with_pixels_per_point(1.0)
        .with_max_steps(1_000_000)
        .wgpu()
        .build_ui_state(
            |ui, app: &mut SheetApp| {
                if !READY.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    READY.store(true, std::sync::atomic::Ordering::Relaxed);
    h.run_steps(10);
    println!("Hangul fallback font: {:?}", gridcraft_ui_egui::theme::hangul_font().map(|(_, p, f)| (p.display().to_string(), f.clone())));
    println!("Korean catalog entries: {}", i18n::korean_entries());

    // Korean cell text through IME: 한글 in an empty cell below the sample data, then 가나다.
    let _ = h.state_mut().session.run("selection.set", json!({"range": "B12"}));
    h.run_steps(2);
    type_hangul(&mut h, &[&["ㅎ", "하", "한"], &["ㄱ", "그", "글"]]);
    type_hangul(&mut h, &[&["ㄱ", "가"], &["ㄴ", "나"], &["ㄷ", "다"]]);
    let v = |h: &H, a: &str| {
        h.state()
            .session
            .active()
            .and_then(|d| d.wb.active().map(|s| s.value(gridcraft_engine::core::CellRef::parse(a).unwrap_or_default())))
            .unwrap_or_default()
    };
    println!("B12 = {:?}, B13 = {:?}", v(&h, "B12"), v(&h, "B13"));
    // An in-progress composition shown in the cell editor.
    ime(&mut h, vec![preedit("ㅎ")]);
    ime(&mut h, vec![preedit("한")]);
    shot(&mut h, &out, "01_home_korean_ime_preedit");
    ime(&mut h, vec![Event::Ime(ImeEvent::Commit("한".into()))]);
    ime(&mut h, vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
    h.run_steps(2);

    for (i, tab) in gridcraft_ui_egui::ribbon::TABS.iter().enumerate() {
        let _ = h.state_mut().run("ui.ribbonTab", json!({"tab": tab}));
        shot(&mut h, &out, &format!("tab_{:02}_{}", i + 2, tab.replace(' ', "_")));
    }
    let _ = h.state_mut().run("ui.ribbonTab", json!({"tab": "Home"}));

    let dialogs = [
        "insertCells",
        "deleteCells",
        "rowHeight",
        "columnWidth",
        "defaultWidth",
        "renameSheet",
        "moveSheet",
        "protectSheet",
        "unprotectSheet",
        "unhideSheet",
        "pasteSpecial",
        "series",
        "comment",
        "insertLink",
        "sparkline",
        "headerFooter",
        "pageSetup",
        "textToColumns",
        "removeDuplicates",
        "goalSeek",
        "subtotal",
        "zoom",
        "defineName",
        "dataValidation",
        "cellIs",
        "containsText",
        "timePeriod",
        "formatCells",
        "insertFunction",
        "find",
        "goTo",
        "goToSpecial",
        "sort",
        "nameManager",
        "manageRules",
        "commandSearch",
        "agents",
        "about",
        "journal",
        "spelling",
        "chartTitle",
        "insertPicture",
        "pickList",
        "saveCopy",
        "saveChanges",
        "start",
    ];
    for name in dialogs {
        h.state_mut().dialog = None;
        h.state_mut().open_dialog(name, json!({}));
        h.run_steps(3);
        let tabs: &[&str] = match name {
            "formatCells" => &["Number", "Alignment", "Font", "Border", "Fill", "Protection"],
            "about" => &["About", "Contributors", "Models"],
            "find" => &["Find", "Replace"],
            _ => &[],
        };
        if tabs.is_empty() {
            if matches!(name, "formatCells" | "insertFunction" | "sort" | "dataValidation" | "find" | "pageSetup") {
                shot(&mut h, &out, &format!("dialog_{name}"));
            } else {
                h.run_steps(3);
            }
        }
        for t in tabs {
            if let Some(d) = h.state_mut().dialog.as_mut() {
                d.tab = t.to_string();
            }
            if name == "formatCells" || name == "find" {
                shot(&mut h, &out, &format!("dialog_{name}_{t}"));
            } else {
                h.run_steps(3);
            }
        }
    }
    h.state_mut().dialog = None;
    for pane in ["comments", "watch", "selection", "formatChart"] {
        h.state_mut().grid.pane = Some(pane.into());
        h.run_steps(4);
    }
    h.state_mut().grid.pane = None;
    h.run_steps(3);
    let misses = i18n::misses();
    std::fs::write(format!("{out}/runtime_misses.txt"), misses.iter().map(|m| m.replace('\n', "\\n")).collect::<Vec<_>>().join("\n") + "\n").unwrap();
    println!("runtime misses (drawn in Korean mode without translation): {}", misses.len());
}
