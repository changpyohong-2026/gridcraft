//! Local (`local/shortcuts`): Excel keys and right-click on the grid, through the whole app,
//! headless. Events are fed as egui-winit 0.36.2 delivers them: Ctrl+(Shift/Alt+)X/C/V arrive as
//! `Event::Cut/Copy/Paste` with no modifiers of their own (the held ones come as `Event::ModifiersChanged`), and a
//! printable key is followed by its `Event::Text` in the same frame.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use egui::{Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::kittest::Queryable;
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type H = egui_kittest::Harness<'static, SheetApp>;

fn harness(session: Session) -> H {
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        SheetApp::new(session, Default::default()),
    );
    h.run_steps(4);
    h
}

fn blank() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn with_values() -> Session {
    let mut s = blank();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1, 2, 3], [4, 5, 6], [7, 8, 9]]})).unwrap();
    s
}

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: true, shift: true, mac_cmd: false, command: true };
const CTRL_ALT: Modifiers = Modifiers { alt: true, ctrl: true, shift: false, mac_cmd: false, command: true };

/// One key press (and release) in one frame, with the key's modifiers also held (`Event::ModifiersChanged`, as egui-winit sends),
/// followed by `text` (what winit types for the key, if any) in the same frame.
fn key_text(h: &mut H, k: Key, m: Modifiers, text: Option<&str>) {
    h.input_mut().events.push(Event::ModifiersChanged(m));
    h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m });
    if let Some(t) = text {
        h.input_mut().events.push(Event::Text(t.into()));
    }
    h.step();
    h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
}

fn key(h: &mut H, k: Key, m: Modifiers) {
    key_text(h, k, m, None);
}

/// An egui-winit clipboard event with `m` held.
fn clip_event(h: &mut H, ev: Event, m: Modifiers) {
    h.input_mut().events.push(Event::ModifiersChanged(m));
    h.input_mut().events.push(ev);
    h.step();
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
}

fn value(h: &H, a: &str) -> Value {
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(CellRef::parse(a).unwrap()))).unwrap()
}

fn sel(h: &H) -> String {
    h.state().session.active().map(|d| d.selection.a1()).unwrap()
}

fn active(h: &H) -> String {
    h.state().session.active().map(|d| d.selection.active.a1()).unwrap()
}

fn style(h: &mut H, a: &str) -> serde_json::Value {
    h.state_mut().session.run("cell.get", json!({"cell": a})).unwrap()["style"].clone()
}

fn dialog(h: &H) -> Option<(String, String)> {
    h.state().dialog.as_ref().map(|d| (d.name.clone(), d.tab.clone()))
}

fn cells_origin(h: &H) -> Pos2 {
    h.state().grid.cells_rect.expect("grid drawn").min
}

fn pointer_click(h: &mut H, at: Pos2, button: PointerButton) {
    h.input_mut().events.push(Event::PointerMoved(at));
    h.step();
    h.input_mut().events.push(Event::PointerButton { pos: at, button, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.input_mut().events.push(Event::PointerButton { pos: at, button, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
}

// ------------------------------------------------------------------ bugs

#[test]
fn ctrl_shift_x_is_strikethrough_not_cut() {
    let mut h = harness(with_values());
    assert_ne!(style(&mut h, "A1")["font"]["strike"], json!(true));
    clip_event(&mut h, Event::Cut, CTRL_SHIFT);
    assert_eq!(style(&mut h, "A1")["font"]["strike"], json!(true), "Ctrl+Shift+X strikes through");
    assert!(h.state().session.clipboard.is_none(), "Ctrl+Shift+X does not cut");
    assert_eq!(value(&h, "A1"), Value::Number(1.0));
    // Plain Ctrl+X still cuts.
    clip_event(&mut h, Event::Cut, CTRL);
    assert!(h.state().session.clipboard.is_some(), "Ctrl+X cuts");
}

#[test]
fn ctrl_5_toggles_strikethrough() {
    let mut h = harness(with_values());
    key(&mut h, Key::Num5, CTRL);
    assert_eq!(style(&mut h, "A1")["font"]["strike"], json!(true));
    key(&mut h, Key::Num5, CTRL);
    assert_ne!(style(&mut h, "A1")["font"]["strike"], json!(true));
}

#[test]
fn shift_space_selects_the_row_without_typing_a_space() {
    let mut h = harness(with_values());
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    // The pointer rests over another cell: egui's Space "fake click" must not select it.
    let o = cells_origin(&h);
    h.input_mut().events.push(Event::PointerMoved(o + vec2(300.0, 200.0)));
    h.run_steps(2);
    key_text(&mut h, Key::Space, Modifiers::SHIFT, Some(" "));
    assert!(h.state().editor.is_none(), "no edit started by the space");
    assert_eq!(sel(&h), "2:2");
    assert_eq!(active(&h), "A2");
    assert_eq!(value(&h, "A2"), Value::Number(4.0));
}

#[test]
fn shift_space_text_in_the_next_frame_is_also_dropped_but_later_typing_works() {
    let mut h = harness(with_values());
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::SHIFT));
    h.input_mut().events.push(Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::SHIFT });
    h.step();
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.input_mut().events.push(Event::Ime(ImeEvent::Commit(" ".into())));
    h.run_steps(3);
    assert!(h.state().editor.is_none(), "a space committed by the input method a frame later is dropped too");
    // Hangul right after still starts an edit.
    h.input_mut().events.push(Event::Ime(ImeEvent::Preedit { text: "ㅎ".into(), active_range_chars: Some(0..1) }));
    h.step();
    h.input_mut().events.push(Event::Ime(ImeEvent::Commit("한".into())));
    h.run_steps(2);
    assert_eq!(h.state().editor.as_ref().map(|e| e.text.clone()).as_deref(), Some("한"));
}

#[test]
fn enter_fake_click_does_not_select_the_hovered_cell() {
    let mut h = harness(with_values());
    let o = cells_origin(&h);
    h.input_mut().events.push(Event::PointerMoved(o + vec2(300.0, 200.0)));
    h.run_steps(2);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(active(&h), "A2", "Enter moves down from A1, ignoring the pointer");
}

#[test]
fn right_click_keeps_a_selection_it_lands_in_and_selects_outside() {
    let mut h = harness(with_values());
    key(&mut h, Key::ArrowRight, Modifiers::SHIFT);
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(sel(&h), "A1:B2");
    let o = cells_origin(&h);
    pointer_click(&mut h, o + vec2(8.0, 8.0), PointerButton::Secondary);
    assert_eq!(sel(&h), "A1:B2", "right-click inside the selection keeps it");
    assert!(h.state().grid.context_menu.is_some(), "cell context menu opens");
    for label in ["Cut", "Copy", "Paste", "Paste Special…", "Insert…", "Delete…", "Clear Contents", "Format Cells…", "Link…", "New Note"] {
        assert!(h.query_by_label(label).is_some(), "cell menu has {label:?}");
    }
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.state().grid.context_menu.is_none());
    pointer_click(&mut h, o + vec2(600.0, 400.0), PointerButton::Secondary);
    assert!(!sel(&h).contains(':'), "right-click outside selects one cell, got {}", sel(&h));
    assert_ne!(active(&h), "A1");
    assert!(h.state().grid.context_menu.is_some());
}

#[test]
fn right_drag_does_not_select() {
    let mut h = harness(with_values());
    let o = cells_origin(&h);
    let (a, b) = (o + vec2(8.0, 8.0), o + vec2(400.0, 300.0));
    h.input_mut().events.push(Event::PointerMoved(a));
    h.step();
    h.input_mut().events.push(Event::PointerButton { pos: a, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    for i in 1..=6 {
        h.input_mut().events.push(Event::PointerMoved(a + (b - a) * (i as f32 / 6.0)));
        h.step();
    }
    h.input_mut().events.push(Event::PointerButton { pos: b, button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    assert_eq!(sel(&h), "A1", "a right-button drag leaves the selection alone");
    // A left drag still selects.
    h.input_mut().events.push(Event::PointerMoved(a));
    h.step();
    h.input_mut().events.push(Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    for i in 1..=6 {
        h.input_mut().events.push(Event::PointerMoved(a + (b - a) * (i as f32 / 6.0)));
        h.step();
    }
    h.input_mut().events.push(Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    assert!(sel(&h).contains(':'), "left drag selects a range, got {}", sel(&h));
}

#[test]
fn row_and_column_header_menus() {
    let mut h = harness(with_values());
    let o = cells_origin(&h);
    // Row header of row 2.
    pointer_click(&mut h, o + vec2(-10.0, 30.0), PointerButton::Secondary);
    assert_eq!(h.state().grid.header_menu.map(|m| m.1), Some(true), "row header menu");
    assert_eq!(sel(&h), "2:2");
    for label in ["Insert", "Delete", "Row Height…", "Hide", "Unhide"] {
        assert!(h.query_by_label(label).is_some(), "row menu has {label:?}");
    }
    h.get_by_label("Hide").click();
    h.run_steps(3);
    let hidden = h.state().session.active().and_then(|d| d.wb.active().map(|s| s.is_row_hidden(1))).unwrap();
    assert!(hidden, "Hide hides row 2");
    // Column header of column C.
    h.input_mut().events.push(Event::PointerMoved(o + vec2(0.0, 300.0)));
    h.run_steps(2);
    pointer_click(&mut h, o + vec2(150.0, -8.0), PointerButton::Secondary);
    assert_eq!(h.state().grid.header_menu.map(|m| m.1), Some(false), "column header menu");
    for label in ["Insert", "Delete", "Column Width…", "Hide", "Unhide"] {
        assert!(h.query_by_label(label).is_some(), "column menu has {label:?}");
    }
}

#[test]
fn sheet_tab_menu_has_the_core_items() {
    let mut h = harness(blank());
    h.get_by_label("Sheet1").click_secondary();
    h.run_steps(3);
    for label in ["Insert Sheet", "Delete", "Rename", "Move or Copy…", "Hide", "Unhide…"] {
        assert!(h.query_by_label(label).is_some(), "tab menu has {label:?}");
    }
    assert!(h.query_by_label_contains("Tab Color").is_some(), "tab menu has the Tab Color submenu");
}

// ------------------------------------------------------------------ shortcuts

#[test]
fn ctrl_alt_v_opens_paste_special_instead_of_pasting() {
    let mut h = harness(with_values());
    clip_event(&mut h, Event::Copy, CTRL);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    clip_event(&mut h, Event::Paste("1".into()), CTRL_ALT);
    assert_eq!(dialog(&h).map(|d| d.0).as_deref(), Some("pasteSpecial"));
    assert_eq!(value(&h, "D1"), Value::Empty, "nothing pasted before the dialog is confirmed");
}

#[test]
fn ctrl_c_and_ctrl_v_paste() {
    let mut h = harness(with_values());
    clip_event(&mut h, Event::Copy, CTRL);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    clip_event(&mut h, Event::Paste("1".into()), CTRL);
    assert_eq!(value(&h, "D1"), Value::Number(1.0));
    assert!(dialog(&h).is_none());
}

#[test]
fn alt_equals_runs_autosum_without_typing_equals() {
    let mut h = harness(with_values());
    for _ in 0..3 {
        key(&mut h, Key::ArrowDown, Modifiers::NONE);
    }
    assert_eq!(active(&h), "A4");
    key_text(&mut h, Key::Equals, Modifiers::ALT, Some("="));
    let ed = h.state().editor.as_ref().map(|e| e.text.clone());
    match ed {
        // AutoSum may leave the formula in the editor for confirmation.
        Some(t) => assert!(t.to_uppercase().starts_with("=SUM("), "editor holds the AutoSum formula, got {t:?}"),
        None => assert_eq!(value(&h, "A4"), Value::Number(12.0)),
    }
}

#[test]
fn ctrl_shift_end_and_home_extend() {
    let mut h = harness(with_values());
    key(&mut h, Key::End, CTRL_SHIFT);
    assert_eq!(sel(&h), "A1:C3");
    assert_eq!(active(&h), "A1");
    key(&mut h, Key::End, CTRL);
    assert_eq!(sel(&h), "C3");
    key(&mut h, Key::Home, CTRL_SHIFT);
    assert_eq!(sel(&h), "A1:C3");
    key(&mut h, Key::End, CTRL);
    key(&mut h, Key::Home, Modifiers::SHIFT);
    assert_eq!(sel(&h), "A3:C3");
    key(&mut h, Key::Home, CTRL);
    assert_eq!(sel(&h), "A1");
}

#[test]
fn ctrl_shift_arrows_extend_to_the_data_edge() {
    let mut h = harness(with_values());
    key(&mut h, Key::ArrowRight, CTRL_SHIFT);
    key(&mut h, Key::ArrowDown, CTRL_SHIFT);
    assert_eq!(sel(&h), "A1:C3");
    key(&mut h, Key::ArrowLeft, CTRL);
    assert_eq!(active(&h), "A1");
}

#[test]
fn ctrl_shift_f_formats_font_and_ctrl_shift_l_filters() {
    let mut h = harness(with_values());
    key(&mut h, Key::F, CTRL_SHIFT);
    assert_eq!(dialog(&h), Some(("formatCells".into(), "Font".into())));
    let has_filter = |h: &H| h.state().session.active().and_then(|d| d.wb.active().map(|s| s.autofilter.is_some())).unwrap();
    assert!(!has_filter(&h), "Ctrl+Shift+F does not filter");
    h.state_mut().dialog = None;
    h.run_steps(2);
    key(&mut h, Key::L, CTRL_SHIFT);
    assert!(has_filter(&h), "Ctrl+Shift+L filters");
    key(&mut h, Key::Num1, CTRL);
    assert_eq!(dialog(&h).map(|d| d.0).as_deref(), Some("formatCells"));
}

#[test]
fn ctrl_minus_and_ctrl_plus_open_cell_dialogs_without_zooming() {
    let mut h = harness(with_values());
    key(&mut h, Key::Minus, CTRL);
    assert_eq!(dialog(&h).map(|d| d.0).as_deref(), Some("deleteCells"));
    assert_eq!(h.ctx.zoom_factor(), 1.0, "Ctrl+- does not zoom the interface");
    h.state_mut().dialog = None;
    h.run_steps(2);
    key(&mut h, Key::Plus, CTRL_SHIFT);
    assert_eq!(dialog(&h).map(|d| d.0).as_deref(), Some("insertCells"));
    h.state_mut().dialog = None;
    h.run_steps(2);
    key(&mut h, Key::Equals, CTRL);
    key(&mut h, Key::Num0, CTRL);
    assert_eq!(h.ctx.zoom_factor(), 1.0, "Ctrl+= / Ctrl+0 do not zoom the interface");
    assert!(!h.ctx.options(|o| o.zoom_with_keyboard));
}

#[test]
fn basic_navigation_and_editing_keys() {
    let mut h = harness(with_values());
    key(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(active(&h), "B1");
    key(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(active(&h), "A1");
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(active(&h), "A2");
    key(&mut h, Key::Enter, Modifiers::SHIFT);
    assert_eq!(active(&h), "A1");
    key(&mut h, Key::ArrowDown, CTRL);
    assert_eq!(active(&h), "A3");
    // F2 edits, Esc cancels.
    key(&mut h, Key::F2, Modifiers::NONE);
    assert!(h.state().editor.is_some());
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.state().editor.is_none());
    assert_eq!(value(&h, "A3"), Value::Number(7.0));
    // Fill down / right.
    key(&mut h, Key::ArrowUp, CTRL);
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    key(&mut h, Key::D, CTRL);
    assert_eq!(value(&h, "A2"), Value::Number(1.0));
    key(&mut h, Key::Z, CTRL);
    assert_eq!(value(&h, "A2"), Value::Number(4.0));
    key(&mut h, Key::Y, CTRL);
    assert_eq!(value(&h, "A2"), Value::Number(1.0));
    // Sheets.
    h.state_mut().session.run("home.insertSheet", json!({})).unwrap();
    h.run_steps(2);
    let sheet = |h: &H| h.state().session.active().map(|d| d.wb.active_sheet).unwrap();
    let s0 = sheet(&h);
    key(&mut h, Key::PageUp, CTRL);
    key(&mut h, Key::PageDown, CTRL);
    assert_eq!(sheet(&h), s0);
    key(&mut h, Key::PageUp, CTRL);
    assert_ne!(sheet(&h), s0);
}

#[test]
fn alt_enter_adds_a_line_in_the_cell() {
    let mut h = harness(blank());
    h.input_mut().events.push(Event::Text("a".into()));
    h.run_steps(2);
    key(&mut h, Key::Enter, Modifiers::ALT);
    h.input_mut().events.push(Event::Text("b".into()));
    h.run_steps(2);
    assert_eq!(h.state().editor.as_ref().map(|e| e.text.clone()).as_deref(), Some("a\nb"));
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(value(&h, "A1"), Value::from("a\nb"));
}

#[test]
fn hangul_ime_still_starts_an_edit_after_new_shortcuts() {
    let mut h = harness(with_values());
    key(&mut h, Key::Num5, CTRL);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    h.input_mut().events.push(Event::Ime(ImeEvent::Preedit { text: "ㄱ".into(), active_range_chars: Some(0..1) }));
    h.run_steps(1);
    assert!(h.state().editor.is_some(), "preedit opens the editor");
    h.input_mut().events.push(Event::Ime(ImeEvent::Commit("가".into())));
    h.run_steps(1);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(value(&h, "A2"), Value::from("가"));
}
