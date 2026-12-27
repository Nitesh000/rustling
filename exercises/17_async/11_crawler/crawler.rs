// crawler: A polite web crawler
//
// A crawler starts at one page, follows all links, and so finds a whole website.
// Search engines do it, and so do programs that look for broken links. This
// project needs nearly everything of this chapter: many requests at once, but not
// too many, and time limits.
//
// The rules:
//
//   - The start page has depth 0, the pages it links to have depth 1, and so on.
//     The depth of a page is the length of the SHORTEST way to it. Pages deeper
//     than `max_depth` are not loaded.
//   - Every page is loaded once. Everything after a `#` is only a place inside a
//     page: `/help#top` and `/help` are the same.
//   - Stay on the website: follow a link only if it has the same scheme and host
//     as the start page. `https://a.com.evil.org/` is not on `https://a.com`!
//   - At most `parallel` requests run at the same time. Use that limit fully.
//   - A page may fail, or take longer than `page_timeout`. Note that in the
//     report, and go on with the others.
//
// YOUR TASK: write `crawl`. Add as many small functions as you like.
//
// Tip: go level by level. First load all pages of one depth, then collect the new
// links for the next. That gives you the right depth without extra work.
//
// Check it:  cargo run -- check crawler
// Stuck?     cargo run -- hint crawler

use std::collections::BTreeMap;
use std::future::Future;
use std::time::Duration;

/// The way to the internet, or in the tests to a small copy of it.
pub trait Web {
    /// Loads a page and returns the addresses of all its links.
    fn links(&self, url: &str) -> impl Future<Output = Result<Vec<String>, String>>;
}

#[derive(Debug, Clone)]
pub struct Limits {
    pub max_depth: usize,
    /// At least 1.
    pub parallel: usize,
    pub page_timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The page was loaded.
    Found {
        depth: usize,
    },
    /// The page could not be loaded, with the message of the error.
    Failed(String),
    TimedOut,
}

/// Crawls a website and reports what happened to every page. The keys are the
/// addresses without `#...`.
pub async fn crawl(web: &impl Web, start: &str, limits: &Limits) -> BTreeMap<String, Outcome> {
    // TODO
    let _ = web;
    todo!("crawl {start} with {limits:?}")
}
