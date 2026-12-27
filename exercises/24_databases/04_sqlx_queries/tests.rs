use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx_queries::{Filter, SCHEMA, book, count, search};

async fn library() -> SqlitePool {
    let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    sqlx::query(SCHEMA).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO books (title, year, type) VALUES
        ('Beowulf', NULL, 'poem'), ('Dune', 1965, 'novel'),
        ('Emma', 1815, 'novel'), ('O''Hara''s Atlas', 2001, 'atlas')",
    )
    .execute(&pool)
    .await
    .unwrap();
    pool
}

async fn titles(filter: Filter) -> Vec<String> {
    let found = search(&library().await, &filter).await;
    found.unwrap_or_else(|e| panic!("{filter:?}: {e}")).into_iter().map(|b| b.title).collect()
}

#[tokio::test]
async fn finds_a_book_by_id() {
    let pool = library().await;
    let dune = book(&pool, 2).await.unwrap().expect("book 2 exists");
    assert_eq!((dune.title.as_str(), dune.kind.as_str()), ("Dune", "novel"));
    assert_eq!(book(&pool, 99).await.unwrap(), None, "an unknown id is None, not an error");
}

#[tokio::test]
async fn a_book_without_a_year_can_be_read() {
    let old = book(&library().await, 1).await.expect("NULL needs a type that can say \"nothing\"");
    assert!(
        format!("{old:?}").contains("year: None"),
        "an unknown year must not become a number like 0: {old:?}"
    );
}

#[tokio::test]
async fn counts() {
    assert_eq!(count(&library().await).await.unwrap(), 4);
}

#[tokio::test]
async fn an_empty_filter_finds_everything() {
    assert_eq!(titles(Filter::default()).await, ["Beowulf", "Dune", "Emma", "O'Hara's Atlas"]);
}

#[tokio::test]
async fn single_filters() {
    let f = Filter { title_contains: Some("m".into()), ..Default::default() };
    assert_eq!(titles(f).await, ["Emma"]);
    let f = Filter { from_year: Some(1965), ..Default::default() };
    assert_eq!(titles(f).await, ["Dune", "O'Hara's Atlas"], "1965 itself is included");
    let f = Filter { kinds: Some(vec!["poem".into(), "atlas".into()]), ..Default::default() };
    assert_eq!(titles(f).await, ["Beowulf", "O'Hara's Atlas"]);
}

#[tokio::test]
async fn filters_combine() {
    let f = Filter {
        title_contains: Some("e".into()),
        from_year: Some(1900),
        kinds: Some(vec!["novel".into(), "poem".into()]),
    };
    assert_eq!(titles(f).await, ["Dune"]);
}

#[tokio::test]
async fn values_are_never_sql() {
    let f = Filter { title_contains: Some("O'Hara".into()), ..Default::default() };
    assert_eq!(titles(f).await, ["O'Hara's Atlas"]);
    let f = Filter { kinds: Some(vec!["x') OR 1=1 --".into()]), ..Default::default() };
    assert!(titles(f).await.is_empty(), "use push_bind for values, never push");
}

#[tokio::test]
async fn an_empty_list_of_kinds_finds_nothing() {
    let f = Filter { kinds: Some(vec![]), ..Default::default() };
    assert!(titles(f).await.is_empty(), "no kind is allowed, so no book matches");
}
