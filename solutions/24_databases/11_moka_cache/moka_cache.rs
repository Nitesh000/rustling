// moka_cache: Caching without surprises (one possible solution)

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
        let names = Cache::builder().max_capacity(10_000).time_to_live(Duration::from_secs(300)).build();
        Users { db, names }
    }

    pub async fn name(&self, id: u64) -> Result<String, Failure> {
        // Only one task per id runs the loading. The others wait for it. An
        // Err is given to all who wait, but it isn't stored. They share it in
        // an Arc, because errors often can't be cloned.
        self.names.try_get_with(id, self.db.load(id)).await.map_err(|shared| (*shared).clone())
    }

    pub async fn rename(&self, id: u64, name: &str) -> Result<(), Failure> {
        // First store, then invalidate. The other way round, a reader in
        // between would put the old name back into the cache.
        let result = self.db.store(id, name).await;
        // Also after an error: after a timeout, the change may have happened.
        self.names.invalidate(&id).await;
        result
    }

    /// For the tests.
    pub fn cache(&self) -> &Cache<u64, String> {
        &self.names
    }
}
