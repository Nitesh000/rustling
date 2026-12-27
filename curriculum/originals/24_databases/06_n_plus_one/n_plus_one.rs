// n_plus_one: One question instead of a thousand
//
// This is the most common reason for slow pages. The code asks for a list of
// N things, and then asks the database again for each of them: N + 1 queries.
// With ten rows on your laptop nobody notices. With 1,000 rows and a database
// on another machine, at 1 ms per question, the page takes a second.
//
// Databases are good at combining tables. Ask for everything at once:
//
//     SELECT a.name, b.title
//     FROM authors a LEFT JOIN books b ON b.author_id = a.id
//
// `LEFT JOIN` keeps authors without a book: their `title` is NULL. A plain
// `JOIN` would drop them.
//
// YOUR TASK: `author_pages` returns the right thing, but too slowly. Make it
// use at most two queries, however many authors there are. db.rs, which
// you don't change, counts them.
//
// Check it:  cargo run -- check n_plus_one
// Stuck?     cargo run -- hint n_plus_one

pub mod db;

use db::Db;
use rusqlite::Result;

#[derive(Debug, PartialEq)]
pub struct AuthorPage {
    pub name: String,
    /// Sorted by year.
    pub books: Vec<String>,
}

/// Returns all authors, sorted by name. If two have the same name, the one
/// with the smaller id comes first.
pub fn author_pages(db: &Db) -> Result<Vec<AuthorPage>> {
    let authors: Vec<(i64, String)> =
        db.query("SELECT id, name FROM authors ORDER BY name, id", [], |r| Ok((r.get(0)?, r.get(1)?)))?;

    let mut pages = Vec::new();
    for (id, name) in authors {
        let books =
            db.query("SELECT title FROM books WHERE author_id = ?1 ORDER BY year", [id], |r| r.get(0))?;
        pages.push(AuthorPage { name, books });
    }
    Ok(pages)
}
