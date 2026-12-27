// rwlocks: Many readers, one writer
//
// A `Mutex` lets one thread in, even if everybody only wants to read. A `RwLock`
// has two ways in:
//
//     let prices = RwLock::new(HashMap::new());
//     prices.read().unwrap().get("tea");          // many readers at once
//     prices.write().unwrap().insert("tea", 3);   // one writer, alone
//
// That suits a cache: mostly reads, few writes. In our cache, a known page works
// fine, but the first request for a new page hangs.
//
// YOUR TASK: repair `get_or_load`. While you are there, look at what happens when
// eight threads ask for the same new page: `load` should run only once.
//
// Check it:  cargo run -- check rwlocks
// Stuck?     cargo run -- hint rwlocks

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
        match self.pages.read().unwrap().get(path) {
            Some(page) => page.clone(),
            None => {
                let page: Arc<str> = load().into();
                self.pages.write().unwrap().insert(path.to_string(), page.clone());
                page
            }
        }
    }
}
