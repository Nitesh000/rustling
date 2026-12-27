use std::sync::Arc;
use std::time::Duration;

use moka_cache::Users;
use moka_cache::backend::{Backend, Failure};

fn users() -> (Arc<Backend>, Arc<Users>) {
    let db = Arc::new(Backend::with(&[(1, "Ada"), (2, "Bo")]));
    (db.clone(), Arc::new(Users::new(db)))
}

#[tokio::test]
async fn the_second_read_comes_from_the_cache() {
    let (db, users) = users();
    for _ in 0..3 {
        assert_eq!(users.name(1).await.unwrap(), "Ada");
    }
    assert_eq!(users.name(2).await.unwrap(), "Bo");
    assert_eq!(db.loads(), 2, "one load for each user");
}

#[tokio::test]
async fn a_stampede_loads_once() {
    let (db, users) = users();
    let tasks: Vec<_> = (0..100)
        .map(|_| {
            let users = users.clone();
            tokio::spawn(async move { users.name(1).await })
        })
        .collect();
    for t in tasks {
        assert_eq!(t.await.unwrap().unwrap(), "Ada");
    }
    assert_eq!(db.loads(), 1, "100 requests at the same moment must cause one load");
}

#[tokio::test]
async fn a_new_name_is_visible_at_once() {
    let (_, users) = users();
    assert_eq!(users.name(1).await.unwrap(), "Ada");
    users.rename(1, "Ada L.").await.unwrap();
    assert_eq!(users.name(1).await.unwrap(), "Ada L.");
}

#[tokio::test]
async fn a_reader_during_the_rename_does_no_harm() {
    let (_, users) = users();
    let reads = async {
        for _ in 0..8 {
            users.name(1).await.unwrap();
            tokio::task::yield_now().await;
        }
    };
    let (renamed, ()) = tokio::join!(users.rename(1, "Ada L."), reads);
    renamed.unwrap();
    assert_eq!(users.name(1).await.unwrap(), "Ada L.", "a reader put the old name back into the cache");
}

#[tokio::test]
async fn errors_are_not_remembered() {
    let (db, users) = users();
    db.set_down(true);
    assert_eq!(users.name(1).await, Err(Failure::Down));
    db.set_down(false);
    assert_eq!(users.name(1).await.unwrap(), "Ada", "the database is back, so this must work again");
    assert_eq!(users.name(3).await, Err(Failure::NotFound));
}

#[tokio::test]
async fn the_cache_has_limits() {
    let (_, users) = users();
    let policy = users.cache().policy();
    assert_eq!(policy.max_capacity(), Some(10_000), "without a limit, a cache is a memory leak");
    assert_eq!(policy.time_to_live(), Some(Duration::from_secs(300)));
}
