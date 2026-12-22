//! `file.reload` reads a file another program changed, in the window it is open in.

use gridcraft_engine::Session;
use serde_json::{Value, json};

fn value(s: &mut Session, cell: &str) -> Value {
    s.execute("cell.get", json!({"cell": cell})).unwrap()["value"].clone()
}

#[test]
fn reload_shows_the_changed_file_on_the_same_sheet_and_selection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shared.xlsx");
    let path = path.to_str().unwrap();
    let mut writer = Session::new();
    writer.new_workbook();
    writer.execute("home.insertSheet", json!({"name": "Data"})).unwrap();
    writer.execute("cell.set", json!({"cell": "B2", "input": "10"})).unwrap();
    writer.execute("cell.set", json!({"cell": "B3", "input": "=B2*2"})).unwrap();
    writer.execute("file.save", json!({"path": path})).unwrap();

    let mut s = Session::new();
    s.execute("file.open", json!({"path": path})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Data"})).unwrap();
    s.execute("selection.set", json!({"range": "C5"})).unwrap();
    let before = s.active().unwrap();
    let (uid, revision, sheet, selected) = (before.uid, before.revision, before.wb.active().unwrap().uid.get(), before.selection.clone());

    // The other program also leaves the file on another sheet and cell.
    writer.execute("cell.set", json!({"cell": "B2", "input": "21"})).unwrap();
    writer.execute("selection.set", json!({"range": "A9"})).unwrap();
    writer.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    writer.execute("file.save", json!({})).unwrap();

    s.execute("file.reload", json!({})).unwrap();
    assert_eq!((value(&mut s, "B2"), value(&mut s, "B3")), (json!(21.0), json!(42.0)));
    let after = s.active().unwrap();
    assert_eq!((after.uid, after.wb.active().unwrap().uid.get()), (uid, sheet));
    assert_eq!(after.selection, selected);
    assert!(after.revision > revision && !after.is_dirty() && after.undo.is_empty());
    assert_eq!((s.documents().len(), s.windows().len()), (1, 1));
}

#[test]
fn reload_keeps_unsaved_changes_unless_forced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("list.csv");
    std::fs::write(&path, "id,note\n007,old\n").unwrap();
    let mut s = Session::new();
    s.execute("file.open", json!({"path": path.to_str().unwrap(), "csvAsText": true})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": "mine"})).unwrap();
    std::fs::write(&path, "id,note\n007,theirs\n").unwrap();
    assert!(s.execute("file.reload", json!({})).is_err());
    assert_eq!(value(&mut s, "B2"), "mine");
    s.execute("file.reload", json!({"force": true})).unwrap();
    // The fields stay text, as the file was opened.
    assert_eq!((value(&mut s, "A2"), value(&mut s, "B2")), (json!("007"), json!("theirs")));
}

#[test]
fn a_failed_reload_leaves_the_workbook_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("list.csv");
    std::fs::write(&path, "a\n1\n").unwrap();
    let mut s = Session::new();
    s.new_workbook();
    assert!(s.execute("file.reload", json!({})).is_err(), "a workbook never saved has nothing to read");
    s.execute("file.open", json!({"path": path.to_str().unwrap()})).unwrap();
    // Truncated: another program is still writing it.
    std::fs::write(&path, "").unwrap();
    assert!(s.execute("file.reload", json!({})).is_err());
    std::fs::remove_file(&path).unwrap();
    assert!(s.execute("file.reload", json!({})).is_err());
    assert_eq!(value(&mut s, "A1"), "a");
}
