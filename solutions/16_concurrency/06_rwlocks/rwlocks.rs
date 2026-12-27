// rwlocks: Many readers, one writer (one possible solution)

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Default)]
pub struct PageCache {
    pages: RwLock<HashMap<String, Arc<str>>>,
}

impl PageCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the page from the cache, or loads and stores it.
    pub fn get_or_load(&self, path: &str, load: impl FnOnce() -> String) -> Arc<str> {
        // A guard inside the expression after `match` lives until the end of the
        // whole `match`. Then `write` waits for our own `read`. A `let` with a
        // semicolon ends the read lock right here.
        let cached = self.pages.read().unwrap().get(path).cloned();
        if let Some(page) = cached {
            return page;
        }

        // Between the two locks another thread may have stored the page, so look
        // again. `entry` does that and calls `load` only if it is still missing.
        //
        // The price: nobody can read while `load` runs. For slow loads you would
        // keep one lock per page, for example an `Arc<OnceLock<..>>` in the map.
        let mut pages = self.pages.write().unwrap();
        pages.entry(path.to_string()).or_insert_with(|| load().into()).clone()
    }
}
