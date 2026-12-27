use n_plus_one::{AuthorPage, author_pages, db::Db};
use rusqlite::Connection;

const SCHEMA: &str = "
    CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE books (author_id INTEGER NOT NULL, title TEXT NOT NULL, year INTEGER NOT NULL);
    CREATE INDEX books_by_author ON books (author_id);";

fn db(rows: &str) -> Db {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn.execute_batch(rows).unwrap();
    Db::new(conn)
}

fn page(name: &str, books: &[&str]) -> AuthorPage {
    AuthorPage { name: name.into(), books: books.iter().map(|b| b.to_string()).collect() }
}

#[test]
fn authors_and_their_books() {
    let db = db("INSERT INTO authors VALUES (1, 'Orwell'), (2, 'Austen');
        INSERT INTO books VALUES (1, 'Nineteen Eighty-Four', 1949), (2, 'Emma', 1815),
            (1, 'Animal Farm', 1945), (2, 'Persuasion', 1817);");
    assert_eq!(
        author_pages(&db).unwrap(),
        [page("Austen", &["Emma", "Persuasion"]), page("Orwell", &["Animal Farm", "Nineteen Eighty-Four"])],
        "authors by name, books by year"
    );
}

#[test]
fn authors_without_books_are_kept() {
    let db = db("INSERT INTO authors VALUES (1, 'Ada'), (2, 'Bo'); INSERT INTO books VALUES (2, 'Boats', 2000);");
    assert_eq!(author_pages(&db).unwrap(), [page("Ada", &[]), page("Bo", &["Boats"])]);
}

#[test]
fn two_people_can_have_the_same_name() {
    let db = db("INSERT INTO authors VALUES (1, 'Kim'), (2, 'Kim');
        INSERT INTO books VALUES (2, 'Later', 1990), (1, 'Mine', 2000);");
    assert_eq!(
        author_pages(&db).unwrap(),
        [page("Kim", &["Mine"]), page("Kim", &["Later"])],
        "the id tells people apart, not the name"
    );
}

#[test]
fn no_authors() {
    assert_eq!(author_pages(&db("")).unwrap(), []);
}

#[test]
fn a_thousand_authors_need_two_queries_at_most() {
    let db = db("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1000)
        INSERT INTO authors SELECT i, printf('author %04d', i) FROM n;
        INSERT INTO books SELECT id, 'book of ' || name, 2000 FROM authors;");
    let pages = author_pages(&db).unwrap();
    assert_eq!(pages.len(), 1000);
    assert_eq!(pages[41], page("author 0042", &["book of author 0042"]));
    assert!(db.queries() <= 2, "{} queries for one page is too many", db.queries());
}
