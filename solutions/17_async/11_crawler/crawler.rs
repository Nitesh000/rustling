// crawler: A polite web crawler (one possible solution)

use std::collections::{BTreeMap, HashSet};
use std::future::Future;
use std::time::Duration;

use futures::{StreamExt, stream};
use tokio::time::timeout;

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

/// The address without the place inside the page.
fn page_of(url: &str) -> &str {
    url.split_once('#').map_or(url, |(page, _)| page)
}

/// Scheme and host: `https://a.com` for `https://a.com/shop?x=1`.
///
/// Comparing whole hosts matters. A plain `starts_with` would also accept
/// `https://a.com.evil.org`.
fn site_of(url: &str) -> &str {
    let host = url.find("://").map_or(0, |i| i + 3);
    let end = url[host..].find(['/', '?', '#']).map_or(url.len(), |i| host + i);
    &url[..end]
}

/// Crawls a website and reports what happened to every page. The keys are the
/// addresses without `#...`.
pub async fn crawl(web: &impl Web, start: &str, limits: &Limits) -> BTreeMap<String, Outcome> {
    let site = site_of(start);
    let start = page_of(start).to_string();

    let mut report = BTreeMap::new();
    // Remembers every address when it is found, not when it is loaded. Otherwise
    // two pages of the same level could both add it.
    let mut seen = HashSet::from([start.clone()]);
    let mut level = vec![start];

    for depth in 0..=limits.max_depth {
        let mut loads = stream::iter(level)
            .map(|url| async move {
                let result = timeout(limits.page_timeout, web.links(&url)).await;
                (url, result)
            })
            // Starts the next request as soon as one is finished.
            .buffer_unordered(limits.parallel);

        let mut next = Vec::new();
        while let Some((url, result)) = loads.next().await {
            let outcome = match result {
                Ok(Ok(links)) => {
                    for link in &links {
                        let link = page_of(link);
                        if site_of(link) == site && seen.insert(link.to_string()) {
                            next.push(link.to_string());
                        }
                    }
                    Outcome::Found { depth }
                }
                Ok(Err(message)) => Outcome::Failed(message),
                Err(_) => Outcome::TimedOut,
            };
            report.insert(url, outcome);
        }
        level = next;
    }
    report
}
