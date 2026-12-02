//! Local probe: clicks points in the headless window, times frames after each click, saves shots.
//! `cargo run --release -p gridcraft-ui-egui --example click_probe -- <out_prefix> [x,y]...`

use gridcraft_ui_egui::SheetApp;

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let out = a[1].clone();
    println!("user doc fonts: {:?}", gridcraft_ui_egui::theme::user_doc_fonts().iter().map(|(f, _)| f.as_str()).collect::<Vec<_>>());
    let app = { let mut s = gridcraft_engine::Session::new(); s.new_workbook(); SheetApp::new(s, Default::default()) };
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
    for _ in 0..10 {
        h.step();
    }
    h.render().unwrap().save(format!("{out}.0.png")).unwrap();
    for (k, xy) in a[2..].iter().enumerate() {
        if let Some(w) = xy.strip_prefix("drag:") {
            let v: Vec<f32> = w.split(',').map(|n| n.parse().unwrap()).collect();
            let p0 = egui::pos2(v[0], v[1]);
            h.input_mut().events.push(egui::Event::PointerMoved(p0));
            h.step();
            h.input_mut().events.push(egui::Event::PointerButton { pos: p0, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
            h.step();
            for i in 1..=20 {
                let p = egui::pos2(v[0], v[1] + v[2] * i as f32 / 20.0);
                h.input_mut().events.push(egui::Event::PointerMoved(p));
                h.step();
            }
            let p1 = egui::pos2(v[0], v[1] + v[2]);
            h.input_mut().events.push(egui::Event::PointerButton { pos: p1, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
            for _ in 0..10 {
                h.step();
            }
            h.render().unwrap().save(format!("{out}.{}.png", k + 1)).unwrap();
            continue;
        }
        if let Some(w) = xy.strip_prefix("wheel:") {
            let v: Vec<f32> = w.split(',').map(|n| n.parse().unwrap()).collect();
            h.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(v[0], v[1])));
            h.step();
            h.input_mut().events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, v[2]), modifiers: Default::default(), phase: egui::TouchPhase::Move });
            for _ in 0..30 {
                h.step();
            }
            h.render().unwrap().save(format!("{out}.{}.png", k + 1)).unwrap();
            continue;
        }
        let (x, y) = xy.split_once(',').unwrap();
        let pos = egui::pos2(x.parse().unwrap(), y.parse().unwrap());
        h.input_mut().events.push(egui::Event::PointerMoved(pos));
        h.step();
        for pressed in [true, false] {
            h.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            h.step();
        }
        let t0 = std::time::Instant::now();
        let mut worst = 0.0f64;
        for _ in 0..120 {
            let t = std::time::Instant::now();
            h.step();
            worst = worst.max(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("click {} at {xy}: 120 frames in {:.2} s, slowest frame {worst:.1} ms", k + 1, t0.elapsed().as_secs_f64());
        h.render().unwrap().save(format!("{out}.{}.png", k + 1)).unwrap();
    }
}
