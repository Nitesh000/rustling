use diesel::connection::SimpleConnection;
use diesel::prelude::*;
use diesel_dsl::{NewTask, Task, TaskChanges, add_task, change_task, open_tasks, workload};

fn db() -> SqliteConnection {
    let mut conn = SqliteConnection::establish(":memory:").unwrap();
    conn.batch_execute(
        "CREATE TABLE tasks (
            id INTEGER PRIMARY KEY, title TEXT NOT NULL,
            assignee TEXT, done BOOLEAN NOT NULL DEFAULT FALSE
        );",
    )
    .unwrap();
    conn
}

fn add(conn: &mut SqliteConnection, title: &str, assignee: Option<&str>) -> Task {
    add_task(conn, &NewTask { title, assignee }).unwrap()
}

fn finish(conn: &mut SqliteConnection, id: i32) {
    change_task(conn, id, &TaskChanges { done: Some(true), ..Default::default() }).unwrap();
}

#[test]
fn a_new_task_comes_back_with_its_id() {
    let mut conn = db();
    add(&mut conn, "first", None);
    let t = add(&mut conn, "write docs", Some("ada"));
    assert_eq!(t, Task { id: 2, title: "write docs".into(), assignee: Some("ada".into()), done: false });
}

#[test]
fn open_tasks_can_be_filtered() {
    let mut conn = db();
    for (title, who) in [("a", Some("ada")), ("b", Some("bo")), ("c", None), ("d", Some("ada"))] {
        add(&mut conn, title, who);
    }
    finish(&mut conn, 1);
    let ids = |tasks: Vec<Task>| tasks.iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(open_tasks(&mut conn, None).unwrap()), [2, 3, 4], "without an assignee, everyone's tasks count");
    assert_eq!(ids(open_tasks(&mut conn, Some("ada")).unwrap()), [4]);
    assert_eq!(ids(open_tasks(&mut conn, Some("zoe")).unwrap()), [0; 0]);
}

#[test]
fn a_change_touches_only_what_it_names() {
    let mut conn = db();
    add(&mut conn, "old", Some("ada"));
    add(&mut conn, "other", Some("bo"));
    let changes = TaskChanges { title: Some("new".into()), ..Default::default() };
    let t = change_task(&mut conn, 1, &changes).unwrap().unwrap();
    assert_eq!(t, Task { id: 1, title: "new".into(), assignee: Some("ada".into()), done: false });
    assert_eq!(open_tasks(&mut conn, Some("bo")).unwrap()[0].title, "other", "only one task may change");
}

#[test]
fn an_assignee_can_be_removed() {
    let mut conn = db();
    add(&mut conn, "a", Some("ada"));
    let t = change_task(&mut conn, 1, &TaskChanges { assignee: Some(None), ..Default::default() }).unwrap();
    assert_eq!(t.unwrap().assignee, None);
}

#[test]
fn an_unknown_task_is_none() {
    let mut conn = db();
    let changes = TaskChanges { done: Some(true), ..Default::default() };
    assert_eq!(change_task(&mut conn, 7, &changes).unwrap(), None);
    assert_eq!(change_task(&mut conn, 7, &TaskChanges::default()).unwrap(), None);
}

#[test]
fn no_changes_are_fine_too() {
    let mut conn = db();
    let t = add(&mut conn, "a", None);
    let same = change_task(&mut conn, t.id, &TaskChanges::default());
    assert_eq!(same.expect("a form that was saved without changes is no error"), Some(t));
}

#[test]
fn workload_counts_open_tasks() {
    let mut conn = db();
    for who in [Some("bo"), Some("ada"), None, Some("ada"), Some("cy")] {
        add(&mut conn, "x", who);
    }
    finish(&mut conn, 5);
    assert_eq!(workload(&mut conn).unwrap(), [(None, 1), (Some("ada".into()), 2), (Some("bo".into()), 1)]);
}
