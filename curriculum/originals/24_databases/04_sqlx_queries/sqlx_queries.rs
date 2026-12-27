// sqlx_queries: Async SQL with sqlx
//
// sqlx talks to PostgreSQL, MySQL and SQLite without blocking a thread. You
// write normal SQL, and `query_as` turns rows into your struct:
//
//     let b: Option<Book> = sqlx::query_as("SELECT * FROM books WHERE id = ?")
//         .bind(id)
//         .fetch_optional(pool)     // or fetch_one, fetch_all
//         .await?;
//
// `derive(FromRow)` matches columns by *name*. A wrong name is an error at
// run time. The macros `sqlx::query!` and `query_as!` find such mistakes while
// compiling, but they need a database (or saved answers) during the build.
//
// `QueryBuilder` puts together SQL whose shape isn't known before. `push`
// adds SQL text, and `push_bind` adds a value safely:
//
//     let mut q = QueryBuilder::new("SELECT * FROM books WHERE 1 = 1");
//     q.push(" AND year >= ").push_bind(1990);
//     q.build_query_as::<Book>().fetch_all(pool).await?;
//
// YOUR TASK: make `Book` fit the table, and write the three functions.
//
// Check it:  cargo run -- check sqlx_queries
// Stuck?     cargo run -- hint sqlx_queries

use sqlx::{FromRow, SqlitePool};

pub const SCHEMA: &str = "CREATE TABLE books (
    id     INTEGER PRIMARY KEY,
    title  TEXT NOT NULL,
    year   INTEGER,
    type   TEXT NOT NULL
)";

#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub year: i64, // unknown for some old books
    pub kind: String, // the column `type`: `type` is a keyword in Rust
}

/// Every field that is `Some` narrows the search.
#[derive(Debug, Default)]
pub struct Filter {
    pub title_contains: Option<String>,
    pub from_year: Option<i64>,
    /// One of these kinds. An empty list finds nothing.
    pub kinds: Option<Vec<String>>,
}

pub async fn book(pool: &SqlitePool, id: i64) -> sqlx::Result<Option<Book>> {
    let _ = pool;
    todo!("fetch book {id}")
}

pub async fn count(pool: &SqlitePool) -> sqlx::Result<i64> {
    let _ = pool;
    todo!("count the books: look at sqlx::query_scalar")
}

/// Returns the books that match, sorted by id.
pub async fn search(pool: &SqlitePool, filter: &Filter) -> sqlx::Result<Vec<Book>> {
    let _ = pool;
    todo!("search with {filter:?}")
}
