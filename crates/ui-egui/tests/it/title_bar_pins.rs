//! Pinning menu commands to the title bar: right-click pins and unpins, a button runs its command,
//! dragging reorders, and buttons without room move into the More commands menu.

use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::{SheetApp, UiState};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness(width: f32) -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    let mut h = crate::common::builder().with_size(egui::vec2(width, 800.0)).build_ui_state(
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

fn right_click(h: &mut Harness, label: &str) {
    h.get_by_label(label).click_secondary();
    h.run_steps(4);
}

fn pinned(h: &Harness) -> Vec<String> {
    h.state().ui.pinned.iter().map(|p| p.label.clone()).collect()
}

fn pin(h: &mut Harness, command: &str) {
    h.state_mut().run("app.titleBar.pin", json!({"command": command})).unwrap();
    h.run_steps(4);
}

#[test]
fn a_menu_item_is_pinned_run_and_unpinned() {
    let mut h = harness(1400.0);
    h.state_mut().run("cell.set", json!({"cell": "A1", "input": "a text much wider than its column"})).unwrap();
    let width = |h: &Harness| h.state().session.active().unwrap().wb.active().unwrap().col_width(0);
    let before = width(&h);
    click(&mut h, "Format");
    right_click(&mut h, "AutoFit Column Width");
    assert_eq!(width(&h), before, "a right-click doesn't run the item");
    click(&mut h, "Pin to Title Bar");
    assert_eq!(pinned(&h), ["AutoFit Column Width"]);

    // The menu closed, so this is the title bar's button.
    click(&mut h, "AutoFit Column Width");
    assert!(width(&h) > before);
    let saved = serde_json::to_vec(&h.state().ui).unwrap();
    assert_eq!(serde_json::from_slice::<UiState>(&saved).unwrap().pinned, h.state().ui.pinned);

    right_click(&mut h, "AutoFit Column Width");
    click(&mut h, "Unpin from Title Bar");
    assert!(pinned(&h).is_empty());
    assert!(h.query_by_label("AutoFit Column Width").is_none());
}

#[test]
fn escape_and_a_click_elsewhere_close_the_pin_menu() {
    let mut h = harness(1400.0);
    for escape in [true, false] {
        click(&mut h, "Format");
        right_click(&mut h, "Hide Rows");
        assert!(h.query_by_label("Pin to Title Bar").is_some());
        if escape {
            h.key_press(egui::Key::Escape);
            h.run_steps(4);
        } else {
            click(&mut h, "Undo");
        }
        assert!(h.query_by_label("Pin to Title Bar").is_none(), "escape: {escape}");
        assert!(pinned(&h).is_empty());
    }
}

#[test]
fn dragging_a_button_reorders_it() {
    let mut h = harness(1400.0);
    for id in ["home.autofitColumnWidth", "data.sortAscending", "home.insertRows"] {
        pin(&mut h, id);
    }
    let before = pinned(&h);
    let first = h.get_by_label(&before[0]).rect();
    let last = h.get_by_label(&before[2]).rect();
    h.drag_at(first.center());
    h.run_steps(2);
    h.hover_at(last.center() + egui::vec2(8.0, 0.0));
    h.run_steps(2);
    h.drop_at(last.center() + egui::vec2(8.0, 0.0));
    h.run_steps(4);
    assert_eq!(pinned(&h), [before[1].clone(), before[2].clone(), before[0].clone()]);
}

#[test]
fn buttons_without_room_are_in_the_more_menu() {
    let ids =
        ["home.insertRows", "home.deleteRows", "home.insertColumns", "home.deleteColumns", "home.hideRows", "home.hideColumns", "home.unhideRows"];
    let mut h = harness(900.0);
    for id in ids {
        pin(&mut h, id);
    }
    let names = pinned(&h);
    let shown = |h: &Harness| names.iter().filter(|n| h.query_by_label(n).is_some()).count();
    assert!(shown(&h) < names.len());
    click(&mut h, "More commands");
    assert_eq!(shown(&h), names.len());
    right_click(&mut h, names.last().unwrap());
    click(&mut h, "Unpin from Title Bar");
    assert_eq!(pinned(&h).len(), names.len() - 1);

    let mut wide = harness(1900.0);
    for id in ids {
        pin(&mut wide, id);
    }
    assert_eq!(shown(&wide), names.len());
}

#[test]
fn unreadable_pins_do_not_reset_the_other_preferences() {
    let ui: UiState = serde_json::from_value(json!({"statusBar": false, "pinned": [{"label": "Hide Rows", "command": "home.hideRows"}, 7]})).unwrap();
    assert_eq!((ui.status_bar, ui.pinned.len()), (false, 1));
    let ui: UiState = serde_json::from_value(json!({"statusBar": false, "pinned": "x"})).unwrap();
    assert!(!ui.status_bar && ui.pinned.is_empty());
}
