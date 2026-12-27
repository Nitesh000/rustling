// moka_cache: Caching without surprises
//
// moka is a cache inside your program. It limits its size, forgets old entries
// (`time_to_live`), and many tasks can use it at once:
//
//     let cache = Cache::builder().max_capacity(1000).build();
//     cache.insert(7, "Ada".to_string()).await;
//     cache.get(&7).await                 // Some("Ada")
//     cache.invalidate(&7).await;
//
// Reading through a cache looks easy: get it, or load it and insert it. But
// when a popular entry expires, a hundred requests miss at the same moment,
// and all of them go to the database. This is a cache stampede, and it has
// taken down large sites. moka can let one task load while the others wait for
// its result.
//
// YOUR TASK: `Users` has three problems. A stampede reaches the database, a
// new name shows up only when the old entry expires, and the cache grows
// without a limit. Repair them. Errors must not be cached. backend.rs, which
// you don't change, plays the slow database.
//
// Check it:  cargo run -- check moka_cache
// Stuck?     cargo run -- hint moka_cache

pub mod backend;

use std::sync::Arc;
use std::time::Duration;

use backend::{Backend, Failure};
use moka::future::Cache;

pub struct Users {
    db: Arc<Backend>,
    names: Cache<u64, String>,
}

impl Users {
    /// Keeps at most 10,000 names, each for 5 minutes.
    pub fn new(db: Arc<Backend>) -> Users {
        let names = Cache::builder().time_to_live(Duration::from_secs(300)).build();
        Users { db, names }
    }

    pub async fn name(&self, id: u64) -> Result<String, Failure> {
        if let Some(name) = self.names.get(&id).await {
            return Ok(name);
        }
        let name = self.db.load(id).await?;
        self.names.insert(id, name.clone()).await;
        Ok(name)
    }

    pub async fn rename(&self, id: u64, name: &str) -> Result<(), Failure> {
        self.db.store(id, name).await
    }

    /// For the tests.
    pub fn cache(&self) -> &Cache<u64, String> {
        &self.names
    }
}
