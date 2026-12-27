use commands::{Command, Editor, InvalidPosition};

fn insert(at: usize, text: &str) -> Command {
    Command::Insert { at, text: text.to_string() }
}

fn delete(from: usize, to: usize) -> Command {
    Command::Delete { range: from..to }
}

fn editor(text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.execute(insert(0, text)).unwrap();
    editor
}

#[test]
fn undo_and_redo_step_by_step() {
    let mut e = editor("tea");
    e.execute(insert(3, " cup")).unwrap();
    e.execute(delete(0, 4)).unwrap();
    assert_eq!(e.text(), "cup");

    let mut seen = Vec::new();
    while e.undo() {
        seen.push(e.text().to_string());
    }
    assert_eq!(seen, ["tea cup", "tea", ""], "undo has to bring deleted text back");
    while e.redo() {
        seen.push(e.text().to_string());
    }
    assert_eq!(seen[3..], ["tea", "tea cup", "cup"]);
    assert!(e.undo(), "after a redo, undo works again");
    assert_eq!(e.text(), "tea cup");
}

#[test]
fn nothing_to_undo() {
    let mut e = Editor::default();
    assert!(!e.undo());
    assert!(!e.redo());
}

#[test]
fn a_new_command_ends_redo() {
    let mut e = editor("tea");
    e.execute(insert(3, " cup")).unwrap();
    e.undo();
    e.execute(insert(3, "pot")).unwrap();
    assert!(!e.redo(), "the undone command belongs to a text that doesn't exist any more");
    assert_eq!(e.text(), "teapot");
}

#[test]
fn errors_change_nothing() {
    let mut e = editor("né");
    e.execute(insert(3, "!")).unwrap();
    e.undo();
    let backwards = Command::Delete { range: std::ops::Range { start: 2, end: 1 } };
    for bad in [insert(2, "x"), insert(4, "x"), delete(0, 2), delete(1, 9), backwards] {
        assert_eq!(e.execute(bad.clone()), Err(InvalidPosition), "{bad:?}");
        assert_eq!(e.text(), "né");
    }
    assert!(e.redo(), "a failed command is no new step, so redo still works");
    assert_eq!(e.text(), "né!");
    e.undo();
    e.undo();
    assert_eq!(e.text(), "", "failed commands must not be in the undo list");
}

#[test]
fn a_group_is_one_step() {
    let mut e = editor("tea");
    // The positions are those after the previous commands of the group.
    let rename = Command::Group(vec![delete(0, 3), insert(0, "coffee"), insert(6, " pot"), delete(0, 1)]);
    e.execute(rename).unwrap();
    assert_eq!(e.text(), "offee pot");
    e.undo();
    assert_eq!(e.text(), "tea", "undo the parts of a group in reverse order");
    e.redo();
    assert_eq!(e.text(), "offee pot");
    e.undo();
    assert_eq!(e.text(), "tea");
}

#[test]
fn a_failed_group_leaves_no_trace() {
    let mut e = editor("tea");
    let group = Command::Group(vec![insert(0, "hot "), Command::Group(vec![delete(0, 1), delete(50, 60)])]);
    assert_eq!(e.execute(group), Err(InvalidPosition));
    assert_eq!(e.text(), "tea", "all or nothing");
    e.undo();
    assert_eq!(e.text(), "");
    assert!(!e.undo());
}
