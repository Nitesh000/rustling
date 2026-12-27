// join_tasks: Three waits for the price of one
//
// Two `.await`s in a row wait one after the other, even if the two have nothing
// to do with each other. Waiting for both at once is faster:
//
//     let (a, b) = tokio::join!(load_a(), load_b());
//     let (a, b) = tokio::try_join!(may_fail_a(), may_fail_b())?;
//
// `try_join!` returns at the first error and doesn't wait for the rest. If you
// have a whole list of futures, `futures::future::join_all` waits for all of them
// and keeps the order of the results.
//
// YOUR TASK: loading the dashboard takes 600 ms, and 300 ms are possible. The
// price list is slow for the same reason. Make both fast. (The clock of the tests
// is paused, so you can't be saved by a fast computer.)
//
// Check it:  cargo run -- check join_tasks
// Stuck?     cargo run -- hint join_tasks

pub mod api;

use api::{Api, ApiError};

#[derive(Debug, PartialEq, Eq)]
pub struct Dashboard {
    pub name: String,
    pub orders: Vec<u32>,
    pub unread: usize,
}

/// Loads everything that the start page shows. Fails as soon as one part fails.
pub async fn load_dashboard(api: &Api, user: u32) -> Result<Dashboard, ApiError> {
    let name = api.user_name(user).await?;
    let orders = api.open_orders(user).await?;
    let unread = api.unread_messages(user).await?;
    Ok(Dashboard { name, orders, unread })
}

/// The prices of all items, in the order of `items`.
pub async fn load_prices(api: &Api, items: &[u32]) -> Vec<u64> {
    let mut prices = Vec::new();
    for &item in items {
        prices.push(api.price(item).await);
    }
    prices
}
