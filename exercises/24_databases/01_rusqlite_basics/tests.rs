use rusqlite::Connection;
use rusqlite_basics::{Contact, add_contact, create_tables, find_contact, list_contacts};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    create_tables(&conn).unwrap();
    conn
}

#[test]
fn a_stored_contact_can_be_found() {
    let conn = db();
    let id = add_contact(&conn, "Ada", Some("555-0100")).unwrap();
    let expected = Contact { id, name: "Ada".into(), phone: Some("555-0100".into()) };
    assert_eq!(find_contact(&conn, "Ada").unwrap(), Some(expected));
}

#[test]
fn every_contact_gets_its_own_id() {
    let conn = db();
    let a = add_contact(&conn, "Ada", None).unwrap();
    let b = add_contact(&conn, "Bo", None).unwrap();
    assert_ne!(a, b, "return the id of the new row, not the number of changed rows");
    assert_eq!(find_contact(&conn, "Bo").unwrap().unwrap().id, b);
}

#[test]
fn a_missing_phone_is_null() {
    let conn = db();
    add_contact(&conn, "Ada", None).unwrap();
    assert_eq!(find_contact(&conn, "Ada").unwrap().unwrap().phone, None);
    let nulls: i64 =
        conn.query_row("SELECT count(*) FROM contacts WHERE phone IS NULL", [], |r| r.get(0)).unwrap();
    assert_eq!(nulls, 1, "None must be stored as NULL, not as an empty text");
}

#[test]
fn an_unknown_name_is_not_an_error() {
    assert_eq!(find_contact(&db(), "Nobody").unwrap(), None);
}

#[test]
fn real_errors_stay_errors() {
    let empty = Connection::open_in_memory().unwrap(); // no tables here
    assert!(
        find_contact(&empty, "Ada").is_err(),
        "the table is missing. Saying \"no such contact\" would hide a broken database"
    );
}

#[test]
fn a_name_can_only_be_used_once() {
    let conn = db();
    add_contact(&conn, "Ada", None).unwrap();
    assert!(add_contact(&conn, "Ada", None).is_err(), "the column is UNIQUE, so pass the error on");
}

#[test]
fn the_list_is_sorted_by_name() {
    let conn = db();
    for name in ["Cy", "Ada", "Bo"] {
        add_contact(&conn, name, None).unwrap();
    }
    let names: Vec<String> = list_contacts(&conn).unwrap().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Ada", "Bo", "Cy"]);
}

#[test]
fn a_broken_row_is_reported() {
    let conn = db();
    add_contact(&conn, "Ada", None).unwrap();
    // SQLite lets you store bytes in a TEXT column. rusqlite refuses to read them as text.
    conn.execute("INSERT INTO contacts (name) VALUES (x'ff00')", []).unwrap();
    assert!(list_contacts(&conn).is_err(), "a row that can't be read must not disappear silently");
}
