//! The title bar's Reload from Disk button: reads the file again after another program changed it,
//! and asks before that drops unsaved changes.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness(s: Session) -> Harness {
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h
}

fn click(h: &mut Harness, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(4);
}

fn a1(h: &mut Harness) -> serde_json::Value {
    h.state_mut().session.execute("cell.get", json!({"cell": "A1"})).unwrap()["value"].clone()
}

#[test]
fn the_button_is_off_without_a_file() {
    let mut s = Session::new();
    s.new_workbook();
    assert!(harness(s).get_by_label("Reload from Disk").accesskit_node().is_disabled());
}

#[test]
fn the_button_reads_the_changed_file_and_asks_before_dropping_changes() {
    let dir = std::env::temp_dir().join(format!("gridcraft-reload-button-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("list.csv");
    std::fs::write(&path, "old\n").unwrap();
    let mut s = Session::new();
    s.execute("file.open", json!({"path": path.to_str().unwrap()})).unwrap();
    let mut h = harness(s);
    std::fs::write(&path, "new\n").unwrap();
    click(&mut h, "Reload from Disk");
    assert_eq!(a1(&mut h), "new");

    h.state_mut().run("cell.set", json!({"cell": "A1", "input": "mine"})).unwrap();
    std::fs::write(&path, "newer\n").unwrap();
    click(&mut h, "Reload from Disk");
    assert_eq!(a1(&mut h), "mine", "it asks first");
    // The question's Cancel, not the formula bar's above it.
    h.get_all_by_label("Cancel").max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run_steps(4);
    assert_eq!((a1(&mut h), h.state().dialog.is_none()), (json!("mine"), true));
    click(&mut h, "Reload from Disk");
    click(&mut h, "Discard Changes and Reload");
    assert_eq!((a1(&mut h), h.state().dialog.is_none()), (json!("newer"), true));
    let _ = std::fs::remove_dir_all(&dir);
}
