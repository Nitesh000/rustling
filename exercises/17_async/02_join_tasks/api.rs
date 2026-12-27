//! A stand-in for three services on the network. You don't need to change it.

use std::time::Duration;

use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError(pub &'static str);

pub struct Api;

impl Api {
    /// Answers after 100 ms.
    pub async fn user_name(&self, user: u32) -> Result<String, ApiError> {
        sleep(Duration::from_millis(100)).await;
        if user == 0 { Err(ApiError("no such user")) } else { Ok(format!("user{user}")) }
    }

    /// Answers after 200 ms.
    pub async fn open_orders(&self, user: u32) -> Result<Vec<u32>, ApiError> {
        sleep(Duration::from_millis(200)).await;
        Ok(vec![user * 10, user * 10 + 1])
    }

    /// Answers after 300 ms.
    pub async fn unread_messages(&self, user: u32) -> Result<usize, ApiError> {
        sleep(Duration::from_millis(300)).await;
        if user == 13 { Err(ApiError("the mailbox is broken")) } else { Ok(user as usize * 2) }
    }

    /// Answers after 10 ms times `item`.
    pub async fn price(&self, item: u32) -> u64 {
        sleep(Duration::from_millis(10) * item).await;
        u64::from(item) * 100
    }
}
