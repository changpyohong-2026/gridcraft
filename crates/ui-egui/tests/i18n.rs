//! Interface language: the `view.language` command, the per-frame language, and catalog coverage
//! of the ribbon tab names.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use gridcraft_ui_egui::i18n::{self, Language};
use serde_json::json;

fn harness() -> egui_kittest::Harness<'static, SheetApp> {
    let mut s = Session::new();
    s.new_workbook();
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        SheetApp::new(s, Default::default()),
    );
    h.run_steps(4);
    h
}

#[test]
fn language_command_switches_and_persists_in_ui_state() {
    let mut h = harness();
    assert_eq!(i18n::current(), Language::En, "an unset language draws English");
    let r = h.state_mut().run("view.language", json!({"code": "ko"})).unwrap();
    assert_eq!(r["language"], "ko");
    h.run_steps(2);
    assert_eq!(h.state().ui.language, "ko", "saved in UiState (ui.json)");
    assert_eq!(i18n::current(), Language::Ko);
    let saved = serde_json::to_value(&h.state().ui).unwrap();
    assert_eq!(saved["language"], "ko");
    assert!(h.state_mut().run("view.language", json!({"code": "xx"})).is_err());
    h.state_mut().run("view.language", json!({"code": "en"})).unwrap();
    h.run_steps(2);
    assert_eq!(i18n::current(), Language::En);
}

#[test]
fn ribbon_tabs_and_core_labels_are_translated() {
    for tab in gridcraft_ui_egui::ribbon::TABS.iter().chain(["Table Design", "Chart Design"].iter()) {
        assert!(i18n::translate(Language::Ko, tab).is_some(), "tab {tab:?} has a Korean name");
    }
    for l in ["Paste", "Format Cells", "Insert Function", "Sort & Filter", "Freeze Panes", "OK", "Cancel"] {
        assert!(i18n::translate(Language::Ko, l).is_some(), "{l:?}");
    }
    assert!(i18n::korean_entries() > 1000);
}
