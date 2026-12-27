// sqlx_queries: Async SQL with sqlx (one possible solution)

use sqlx::{FromRow, QueryBuilder, SqlitePool};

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
    pub year: Option<i64>, // the column can be NULL
    #[sqlx(rename = "type")]
    pub kind: String,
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
    sqlx::query_as("SELECT id, title, year, type FROM books WHERE id = ?").bind(id).fetch_optional(pool).await
}

pub async fn count(pool: &SqlitePool) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT count(*) FROM books").fetch_one(pool).await
}

/// Returns the books that match, sorted by id.
pub async fn search(pool: &SqlitePool, filter: &Filter) -> sqlx::Result<Vec<Book>> {
    // `WHERE 1 = 1` lets every condition start with AND.
    let mut q = QueryBuilder::new("SELECT id, title, year, type FROM books WHERE 1 = 1");
    if let Some(part) = &filter.title_contains {
        // instr has no wildcards, so there is nothing to escape.
        q.push(" AND instr(title, ").push_bind(part).push(") > 0");
    }
    if let Some(year) = filter.from_year {
        q.push(" AND year >= ").push_bind(year);
    }
    if let Some(kinds) = &filter.kinds {
        // One value can't stand for a list: `IN (?)` compares with one text.
        q.push(" AND type IN (");
        let mut list = q.separated(", ");
        for kind in kinds {
            list.push_bind(kind);
        }
        q.push(")");
    }
    q.push(" ORDER BY id");
    q.build_query_as().fetch_all(pool).await
}
