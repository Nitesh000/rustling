// n_plus_one: One question instead of a thousand (one possible solution)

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
    // The title is an Option: LEFT JOIN gives authors without books a NULL.
    let rows: Vec<(i64, String, Option<String>)> = db.query(
        "SELECT a.id, a.name, b.title
        FROM authors a LEFT JOIN books b ON b.author_id = a.id
        ORDER BY a.name, a.id, b.year",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;

    // The rows of an author follow each other. A new id starts a new page.
    // Comparing names instead would merge two people with the same name.
    let mut pages: Vec<AuthorPage> = Vec::new();
    let mut current = None;
    for (id, name, title) in rows {
        if current != Some(id) {
            current = Some(id);
            pages.push(AuthorPage { name, books: vec![] });
        }
        if let (Some(page), Some(title)) = (pages.last_mut(), title) {
            page.books.push(title);
        }
    }
    Ok(pages)
}
