use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::time::Duration;

use crawler::{Limits, Outcome, Web, crawl};
use tokio::time::{Instant, sleep};

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

/// A website in memory. Every page has a loading time in ms and a list of links.
#[derive(Default)]
struct FakeWeb {
    pages: BTreeMap<String, (u64, Vec<String>)>,
    requests: RefCell<Vec<String>>,
    active: Cell<usize>,
    most: Cell<usize>,
}

/// Short addresses like "/a" belong to our site.
fn full(url: &str) -> String {
    if url.starts_with('/') { format!("https://a.com{url}") } else { url.to_string() }
}

impl FakeWeb {
    fn new(pages: &[(&str, u64, &[&str])]) -> Self {
        let page = |&(url, ms, links): &(&str, u64, &[&str])| {
            (full(url), (ms, links.iter().map(|l| full(l)).collect()))
        };
        Self { pages: pages.iter().map(page).collect(), ..Self::default() }
    }
}

impl Web for FakeWeb {
    async fn links(&self, url: &str) -> Result<Vec<String>, String> {
        self.requests.borrow_mut().push(url.to_string());
        self.active.set(self.active.get() + 1);
        self.most.set(self.most.get().max(self.active.get()));
        let page = self.pages.get(url);
        sleep(Duration::from_millis(page.map_or(10, |p| p.0))).await;
        self.active.set(self.active.get() - 1);
        page.map(|p| p.1.clone()).ok_or_else(|| "404".to_string())
    }
}

fn limits(max_depth: usize, parallel: usize) -> Limits {
    Limits { max_depth, parallel, page_timeout: Duration::from_secs(1) }
}

fn found(depth: usize) -> Outcome {
    Outcome::Found { depth }
}

/// The expected report, with short addresses.
fn report<const N: usize>(pages: [(&str, Outcome); N]) -> BTreeMap<String, Outcome> {
    pages.into_iter().map(|(url, outcome)| (full(url), outcome)).collect()
}

#[tokio::test(start_paused = true)]
async fn finds_all_pages() {
    let web = FakeWeb::new(&[
        ("/", 10, &["/a", "/b"]),
        ("/a", 10, &["/c"]),
        ("/b", 10, &[]),
        ("/c", 10, &[]),
    ]);
    let pages = crawl(&web, "https://a.com/", &limits(9, 4)).await;
    let expected = [("/", found(0)), ("/a", found(1)), ("/b", found(1)), ("/c", found(2))];
    assert_eq!(pages, report(expected));
}

#[tokio::test(start_paused = true)]
async fn circles_and_repeated_links() {
    let web = FakeWeb::new(&[
        ("/", 10, &["/", "/a", "/a", "/b"]),
        ("/a", 10, &["/", "/b", "/c"]),
        ("/b", 10, &["/a", "/c"]),
        ("/c", 10, &["/"]),
    ]);
    let pages = crawl(&web, "https://a.com/", &limits(100, 4)).await;
    assert_eq!(pages.len(), 4);
    let mut requests = web.requests.take();
    requests.sort();
    assert_eq!(requests, ["/", "/a", "/b", "/c"].map(full), "load every page exactly once");
}

#[tokio::test(start_paused = true)]
async fn a_place_inside_a_page_is_not_a_page() {
    let web = FakeWeb::new(&[("/", 10, &["/#top", "/a#x", "/a#y", "/a"]), ("/a", 10, &["#z"])]);
    let pages = crawl(&web, "https://a.com/#start", &limits(5, 4)).await;
    assert_eq!(pages, report([("/", found(0)), ("/a", found(1))]));
    assert_eq!(web.requests.borrow().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn stays_on_the_website() {
    let web = FakeWeb::new(&[(
        "/",
        10,
        &["https://b.com/", "https://a.com.evil.org/", "http://a.com/", "https://a.com?q=1"],
    )]);
    let pages = crawl(&web, "https://a.com/", &limits(5, 4)).await;
    let failed = Outcome::Failed("404".to_string());
    assert_eq!(
        pages,
        report([("/", found(0)), ("https://a.com?q=1", failed)]),
        "only https://a.com?q=1 has the same scheme and host"
    );
}

#[tokio::test(start_paused = true)]
async fn the_depth_is_limited() {
    let web = FakeWeb::new(&[("/", 10, &["/1"]), ("/1", 10, &["/2"]), ("/2", 10, &["/3"])]);
    let start = "https://a.com/";
    assert_eq!(crawl(&web, start, &limits(0, 4)).await, report([("/", found(0))]));
    let pages = crawl(&web, start, &limits(1, 4)).await;
    assert_eq!(pages, report([("/", found(0)), ("/1", found(1))]));
}

#[tokio::test(start_paused = true)]
async fn the_shortest_way_counts() {
    // The long way /quick1, /quick2, /goal is faster than the direct way /slow, /goal.
    let web = FakeWeb::new(&[
        ("/", 10, &["/slow", "/quick1"]),
        ("/slow", 500, &["/goal"]),
        ("/quick1", 10, &["/quick2"]),
        ("/quick2", 10, &["/goal"]),
        ("/goal", 10, &["/last"]),
        ("/last", 10, &[]),
    ]);
    let pages = crawl(&web, "https://a.com/", &limits(3, 4)).await;
    assert_eq!(pages[&full("/goal")], found(2), "/ -> /slow -> /goal is the shortest way");
    assert_eq!(pages.get(&full("/last")), Some(&found(3)), "/last is at depth 3, not deeper");
}

#[tokio::test(start_paused = true)]
async fn many_requests_at_once_but_not_too_many() {
    let web = FakeWeb::new(&[
        ("/", 100, &["/1", "/2", "/3", "/4", "/5", "/6"]),
        ("/1", 100, &[]),
        ("/2", 100, &[]),
        ("/3", 100, &[]),
        ("/4", 100, &[]),
        ("/5", 100, &[]),
        ("/6", 100, &[]),
    ]);
    let start = Instant::now();
    crawl(&web, "https://a.com/", &limits(5, 3)).await;
    assert_eq!(web.most.get(), 3, "requests at the same time, and the limit is 3");
    assert_eq!(since(start), 300, "the start page, then 6 pages in two groups of 3");
}

#[tokio::test(start_paused = true)]
async fn a_slow_page_doesnt_block_a_place_for_others() {
    // While /slow is loading, the other place can handle all the quick ones.
    let web = FakeWeb::new(&[
        ("/", 10, &["/slow", "/1", "/2", "/3"]),
        ("/slow", 300, &[]),
        ("/1", 100, &[]),
        ("/2", 100, &[]),
        ("/3", 100, &[]),
    ]);
    let start = Instant::now();
    crawl(&web, "https://a.com/", &limits(5, 2)).await;
    assert_eq!(since(start), 310, "start the next request as soon as any other one is finished");
}

#[tokio::test(start_paused = true)]
async fn broken_and_endless_pages_are_reported() {
    let web = FakeWeb::new(&[
        ("/", 10, &["/gone", "/endless", "/ok"]),
        ("/endless", 1_000_000, &[]),
        ("/ok", 10, &["/more"]),
        ("/more", 10, &[]),
    ]);
    let start = Instant::now();
    let pages = crawl(&web, "https://a.com/", &limits(5, 4)).await;
    let expected = report([
        ("/", found(0)),
        ("/gone", Outcome::Failed("404".to_string())),
        ("/endless", Outcome::TimedOut),
        ("/ok", found(1)),
        ("/more", found(2)),
    ]);
    assert_eq!(pages, expected);
    assert!(since(start) < 1100, "one page may take 1000 ms at most");
}
