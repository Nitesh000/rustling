use rusqlite::Connection;
use sql_injection::{list_sorted, log_in, search};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        r"CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, age INTEGER, token TEXT);
        INSERT INTO users (name, age, token) VALUES
            ('ada', 36, 'secret-a'), ('O''Brien', 29, 'secret-b'),
            ('100% wool', 50, 'secret-c'), ('snake_case', 7, 'secret-d'), ('back\slash', 8, 'secret-e');",
    )
    .unwrap();
    conn
}

#[test]
fn friendly_users_can_log_in() {
    let conn = db();
    assert_eq!(log_in(&conn, "ada", "secret-a").unwrap(), Some(1));
    assert_eq!(log_in(&conn, "ada", "wrong").unwrap(), None);
}

#[test]
fn names_with_quotes_work() {
    let conn = db();
    let id = log_in(&conn, "O'Brien", "secret-b").expect("a quote in a name is no SQL error");
    assert_eq!(id, Some(2));
    assert_eq!(search(&conn, "O'B").expect("a quote is only a letter"), ["O'Brien"]);
}

#[test]
fn attackers_stay_outside() {
    let conn = db();
    for (name, token) in [("' OR 1=1 --", "x"), ("ada' --", "x"), ("ada", "' OR '1'='1")] {
        let got = log_in(&conn, name, token).ok().flatten();
        assert_eq!(got, None, "name {name:?} and token {token:?} must not log anybody in");
    }
}

#[test]
fn search_leaks_no_other_columns() {
    let conn = db();
    let found = search(&conn, "zzz' UNION SELECT token FROM users --").unwrap_or_default();
    assert!(found.is_empty(), "the search returned secrets: {found:?}");
}

#[test]
fn search_finds_parts_of_names() {
    assert_eq!(search(&db(), "a").unwrap(), ["ada", "back\\slash", "snake_case"]);
}

#[test]
fn wildcards_are_ordinary_letters() {
    let conn = db();
    assert_eq!(search(&conn, "%").unwrap(), ["100% wool"], "only one name has a % in it");
    assert_eq!(search(&conn, "_").unwrap(), ["snake_case"], "only one name has a _ in it");
    assert_eq!(search(&conn, "\\").unwrap(), ["back\\slash"], "only one name has a backslash in it");
}

#[test]
fn sorting_works() {
    let conn = db();
    assert_eq!(list_sorted(&conn, "age").unwrap()[0], "snake_case", "the youngest comes first");
    assert_eq!(list_sorted(&conn, "name").unwrap()[0], "100% wool");
}

#[test]
fn only_known_columns_can_be_sorted_by() {
    let conn = db();
    for sort in ["token", "id", "", "(CASE WHEN (SELECT 1) THEN name ELSE age END)", "name DESC"] {
        assert!(list_sorted(&conn, sort).is_err(), "sorting by {sort:?} must be refused");
    }
}
