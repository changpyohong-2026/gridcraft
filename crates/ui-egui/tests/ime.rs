//! Input-method (Hangul) composition through the whole app, headless: real `egui::Event::Ime`
//! events as egui-winit delivers them (egui-winit 0.36.2 `on_ime`), one frame at a time.
//!
//! What is checked on every frame: the focused grid or editor publishes `PlatformOutput::ime`
//! (otherwise egui-winit turns the input method off and the first key arrives as Latin text), and
//! never asks to interrupt the composition (that makes winit recreate the X11 input context).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use egui::{Event, ImeEvent, Key, Modifiers};
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;

type H = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> H {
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

fn preedit(t: &str) -> Event {
    Event::Ime(ImeEvent::Preedit { text: t.into(), active_range_chars: Some(0..t.chars().count()) })
}

fn commit(t: &str) -> Event {
    Event::Ime(ImeEvent::Commit(t.into()))
}

fn enter() -> [Event; 2] {
    [
        Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
        Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
    ]
}

/// Feeds one frame's events, steps one frame and checks the IME request of that frame.
fn frame(h: &mut H, events: impl IntoIterator<Item = Event>, what: &str) {
    h.input_mut().events.extend(events);
    h.step();
    let ime = h.output().platform_output.ime;
    let ime = ime.unwrap_or_else(|| panic!("{what}: no IME request this frame (egui-winit would disable the input method)"));
    assert!(!ime.should_interrupt_composition, "{what}: the frame interrupts the composition (X11 input context would be recreated)");
}

fn editor_text(h: &H) -> Option<String> {
    h.state().editor.as_ref().map(|e| e.text.clone())
}

fn value(h: &H, a: &str) -> Value {
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(CellRef::parse(a).unwrap()))).unwrap()
}

fn active(h: &H) -> String {
    h.state().session.active().map(|d| d.selection.active.a1()).unwrap()
}

#[test]
fn idle_grid_requests_ime_before_the_first_key() {
    let mut h = harness();
    frame(&mut h, [], "idle grid");
    let ime = h.output().platform_output.ime.unwrap();
    assert!(ime.rect.width() > 0.0 && ime.rect.height() > 0.0, "IME rect covers the active cell");
    assert_eq!(ime.cursor_rect.min, ime.rect.min, "caret at the cell's start");
    assert!(h.state().editor.is_none());
}

#[test]
fn no_ime_request_while_a_message_box_has_the_keyboard() {
    let mut h = harness();
    h.state_mut().message = Some(("GridCraft".into(), "busy".into()));
    h.run_steps(2);
    assert!(h.output().platform_output.ime.is_none());
}

/// 한글 typed with a 2-set Hangul input method: g k s → ㅎ 하 한, r → Commit(한) + Preedit(ㄱ) in
/// one frame, m f → 그 글, Enter → Commit(글) then Enter.
#[test]
fn hangul_composes_in_the_cell_from_the_first_jamo() {
    let mut h = harness();
    frame(&mut h, [preedit("ㅎ")], "first jamo");
    assert_eq!(editor_text(&h).as_deref(), Some("ㅎ"), "the first jamo opens the editor and shows as preedit");
    frame(&mut h, [], "editor focused");
    frame(&mut h, [preedit("하")], "하");
    frame(&mut h, [preedit("한")], "한");
    assert_eq!(editor_text(&h).as_deref(), Some("한"), "preedit replaces itself, no duplication");
    frame(&mut h, [commit("한"), preedit("ㄱ")], "commit + next jamo");
    assert_eq!(editor_text(&h).as_deref(), Some("한ㄱ"), "commit kept once and next syllable's preedit shown");
    frame(&mut h, [preedit("그")], "그");
    frame(&mut h, [preedit("글")], "글");
    assert_eq!(editor_text(&h).as_deref(), Some("한글"));
    frame(&mut h, [commit("글")], "final commit");
    frame(&mut h, enter(), "enter");
    frame(&mut h, [], "after commit");
    assert!(h.state().editor.is_none(), "Enter commits the cell");
    assert_eq!(value(&h, "A1"), Value::from("한글"), "no Latin leak, no duplicated syllable");
    assert_eq!(active(&h), "A2");
    // The grid has the keyboard (and the input method) again: a second entry composes the same way.
    frame(&mut h, [preedit("ㄱ")], "second cell first jamo");
    frame(&mut h, [preedit("가")], "가");
    frame(&mut h, [commit("가")], "commit 가");
    frame(&mut h, enter(), "enter 2");
    frame(&mut h, [], "after commit 2");
    assert_eq!(value(&h, "A2"), Value::from("가"));
}

/// The input method commits and Enter arrives in the same frame.
#[test]
fn commit_and_enter_in_one_frame() {
    let mut h = harness();
    frame(&mut h, [preedit("ㄴ")], "ㄴ");
    frame(&mut h, [preedit("나")], "나");
    frame(&mut h, [commit("나")].into_iter().chain(enter()), "commit+enter");
    frame(&mut h, [], "after");
    assert_eq!(value(&h, "A1"), Value::from("나"));
    assert_eq!(active(&h), "A2");
}

/// An input method that sends only commits (no preedit) still opens the editor with the text once.
#[test]
fn commit_without_preedit_opens_editor_once() {
    let mut h = harness();
    frame(&mut h, [commit("한")], "commit only");
    assert_eq!(editor_text(&h).as_deref(), Some("한"));
    frame(&mut h, [Event::Text("a".into())], "latin after");
    assert_eq!(editor_text(&h).as_deref(), Some("한a"), "later Latin text appends, commit not duplicated");
    let caret = h.state().editor.as_ref().unwrap().caret;
    assert_eq!(caret, 2);
}

/// Empty preedits (input method idle / cleared) do not start editing.
#[test]
fn empty_preedit_does_not_start_editing() {
    let mut h = harness();
    frame(&mut h, [preedit(""), commit("")], "empty");
    assert!(h.state().editor.is_none());
}

/// Plain Latin typing still starts the edit exactly as before.
#[test]
fn latin_text_still_starts_editing() {
    let mut h = harness();
    frame(&mut h, [Event::Text("x".into())], "latin");
    frame(&mut h, [Event::Text("y".into())], "latin 2");
    assert_eq!(editor_text(&h).as_deref(), Some("xy"));
}

/// Editing in the formula bar composes Hangul through its own TextEdit.
#[test]
fn formula_bar_composes_hangul() {
    let mut h = harness();
    h.state_mut().begin_edit(None, true);
    h.run_steps(2);
    frame(&mut h, [preedit("ㅎ")], "fb ㅎ");
    frame(&mut h, [preedit("한")], "fb 한");
    assert_eq!(editor_text(&h).as_deref(), Some("한"));
    frame(&mut h, [commit("한"), preedit("ㄱ")], "fb commit");
    frame(&mut h, [preedit("글")], "fb 글");
    frame(&mut h, [commit("글")], "fb commit 2");
    assert_eq!(editor_text(&h).as_deref(), Some("한글"));
    frame(&mut h, enter(), "fb enter");
    frame(&mut h, [], "fb after");
    assert_eq!(value(&h, "A1"), Value::from("한글"));
}

/// A real pointer click on another cell moves the selection without interrupting the input
/// method (no `request_focus` on the already-focused grid), and composition still starts there.
#[test]
fn pointer_click_on_another_cell_keeps_the_input_method() {
    let mut h = harness();
    frame(&mut h, [], "idle");
    let rect = h.output().platform_output.ime.unwrap().rect;
    let target = rect.center() + egui::vec2(rect.width() * 2.0, rect.height() * 3.0);
    frame(&mut h, [Event::PointerMoved(target)], "move");
    let press = |pressed| Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    frame(&mut h, [press(true)], "press");
    frame(&mut h, [press(false)], "release");
    frame(&mut h, [], "after click");
    assert_eq!(active(&h), "C4", "the click selected another cell");
    frame(&mut h, [preedit("ㅎ")], "jamo after click");
    frame(&mut h, [commit("하")].into_iter().chain(enter()), "commit");
    frame(&mut h, [], "done");
    assert_eq!(value(&h, "C4"), Value::from("하"));
}
