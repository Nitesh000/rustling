//! A web service that returns its users in pages. You don't need to change it.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError(pub String);

#[derive(Debug, Clone)]
pub struct Page {
    pub users: Vec<User>,
    /// The number of the next page, or `None` on the last one.
    pub next: Option<usize>,
}

pub struct Api {
    pages: Vec<Result<Vec<User>, ApiError>>,
    requests: AtomicUsize,
}

impl Api {
    pub fn new(pages: Vec<Result<Vec<User>, ApiError>>) -> Self {
        Self { pages, requests: AtomicUsize::new(0) }
    }

    /// How many pages were requested so far.
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Relaxed)
    }

    /// Loads one page. The first one has the number 0.
    pub async fn page(&self, number: usize) -> Result<Page, ApiError> {
        self.requests.fetch_add(1, Ordering::Relaxed);
        sleep(Duration::from_millis(100)).await;
        let users = self.pages[number].clone()?;
        let next = (number + 1 < self.pages.len()).then_some(number + 1);
        Ok(Page { users, next })
    }
}
