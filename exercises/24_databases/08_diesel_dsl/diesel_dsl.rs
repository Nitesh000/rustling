// diesel_dsl: SQL that the compiler checks
//
// Diesel describes tables in Rust. Queries are built from methods, and a
// wrong column or a wrong type doesn't compile:
//
//     tasks::table
//         .filter(tasks::done.eq(false))
//         .order(tasks::id)
//         .select(Task::as_select())
//         .load(conn)?;                       // Vec<Task>
//
// Three traits connect structs with tables: `Selectable` reads rows,
// `Insertable` writes new ones, and `AsChangeset` updates some columns. In a
// changeset, `None` means "leave this column alone". So a column that can be
// NULL needs two layers: `Some(None)` writes NULL.
//
// Every added method changes the type of a query. When an `if` decides about a
// filter, call `.into_boxed()` first: it gives all of them the same type.
//
// YOUR TASK: write the four functions.
//
// Check it:  cargo run -- check diesel_dsl
// Stuck?     cargo run -- hint diesel_dsl

use diesel::prelude::*;
// Diesel needs the SQLite library. This crate brings its own copy.
use libsqlite3_sys as _;

diesel::table! {
    tasks (id) {
        id -> Integer,
        title -> Text,
        assignee -> Nullable<Text>,
        done -> Bool,
    }
}

#[derive(Debug, Clone, PartialEq, Queryable, Selectable)]
#[diesel(table_name = tasks, check_for_backend(diesel::sqlite::Sqlite))]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub assignee: Option<String>,
    pub done: bool,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = tasks)]
pub struct NewTask<'a> {
    pub title: &'a str,
    pub assignee: Option<&'a str>,
}

#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = tasks)]
pub struct TaskChanges {
    pub title: Option<String>,
    /// `Some(None)` takes the task away from its assignee.
    pub assignee: Option<Option<String>>,
    pub done: Option<bool>,
}

/// Stores a task and returns it with its new id.
pub fn add_task(conn: &mut SqliteConnection, new: &NewTask) -> QueryResult<Task> {
    let _ = conn;
    todo!("insert {new:?}")
}

/// Returns the tasks that aren't done, sorted by id. With an assignee, only
/// the tasks of this person.
pub fn open_tasks(conn: &mut SqliteConnection, assignee: Option<&str>) -> QueryResult<Vec<Task>> {
    let _ = conn;
    todo!("open tasks of {assignee:?}")
}

/// Changes a task and returns the new version. `Ok(None)`: no such task.
/// Without any changes it returns the task as it is.
pub fn change_task(conn: &mut SqliteConnection, id: i32, changes: &TaskChanges) -> QueryResult<Option<Task>> {
    let _ = conn;
    todo!("change task {id}: {changes:?}")
}

/// Returns how many open tasks each person has, sorted by name. Tasks without
/// an assignee are counted under `None`, which comes first.
pub fn workload(conn: &mut SqliteConnection) -> QueryResult<Vec<(Option<String>, i64)>> {
    let _ = conn;
    todo!("count open tasks with group_by")
}
