// join_tasks: Three waits for the price of one (one possible solution)

pub mod api;

use api::{Api, ApiError};
use futures::future::join_all;

#[derive(Debug, PartialEq, Eq)]
pub struct Dashboard {
    pub name: String,
    pub orders: Vec<u32>,
    pub unread: usize,
}

/// Loads everything that the start page shows. Fails as soon as one part fails.
pub async fn load_dashboard(api: &Api, user: u32) -> Result<Dashboard, ApiError> {
    // `join!` would also be parallel, but it waits for all three even when the
    // first answer is already an error.
    let (name, orders, unread) = tokio::try_join!(
        api.user_name(user),
        api.open_orders(user),
        api.unread_messages(user),
    )?;
    Ok(Dashboard { name, orders, unread })
}

/// The prices of all items, in the order of `items`.
pub async fn load_prices(api: &Api, items: &[u32]) -> Vec<u64> {
    // The futures borrow `api`. `tokio::spawn` would demand an `Arc` here.
    join_all(items.iter().map(|&item| api.price(item))).await
}
