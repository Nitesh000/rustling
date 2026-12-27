// diesel_dsl: SQL that the compiler checks (one possible solution)

use diesel::dsl::count_star;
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
    // RETURNING gives back the stored row, so no second query is needed.
    diesel::insert_into(tasks::table).values(new).returning(Task::as_returning()).get_result(conn)
}

/// Returns the tasks that aren't done, sorted by id. With an assignee, only
/// the tasks of this person.
pub fn open_tasks(conn: &mut SqliteConnection, assignee: Option<&str>) -> QueryResult<Vec<Task>> {
    let mut query = tasks::table.filter(tasks::done.eq(false)).select(Task::as_select()).into_boxed();
    if let Some(name) = assignee {
        query = query.filter(tasks::assignee.eq(name));
    }
    query.order(tasks::id).load(conn)
}

/// Changes a task and returns the new version. `Ok(None)`: no such task.
/// Without any changes it returns the task as it is.
pub fn change_task(conn: &mut SqliteConnection, id: i32, changes: &TaskChanges) -> QueryResult<Option<Task>> {
    // An UPDATE without any column isn't valid SQL, and Diesel refuses it.
    if matches!(changes, TaskChanges { title: None, assignee: None, done: None }) {
        return tasks::table.find(id).select(Task::as_select()).first(conn).optional();
    }
    diesel::update(tasks::table.find(id)).set(changes).returning(Task::as_returning()).get_result(conn).optional()
}

/// Returns how many open tasks each person has, sorted by name. Tasks without
/// an assignee are counted under `None`, which comes first.
pub fn workload(conn: &mut SqliteConnection) -> QueryResult<Vec<(Option<String>, i64)>> {
    tasks::table
        .filter(tasks::done.eq(false))
        .group_by(tasks::assignee)
        .select((tasks::assignee, count_star()))
        .order(tasks::assignee) // SQLite sorts NULL before everything else
        .load(conn)
}
