// seeded_random: A shop full of fake orders
//
// Good test data looks real, there is plenty of it, and it is THE SAME in every
// run. A random number generator with a seed gives you that: the same seed
// always produces the same numbers.
//
//     let mut rng = StdRng::seed_from_u64(42);
//     rng.random_range(1..=6)          // a dice
//     rng.random_bool(0.25)            // true in one of four cases
//     ["a", "b"].choose(&mut rng)      // Option<&&str>
//
// One wrong call ruins it: `rand::rng()`, `Uuid::new_v4()` and `Utc::now()`
// give something new each time, and so does the order of a `HashMap`.
//
// YOUR TASK: write `generate`. It combines the crates of this chapter. The
// rules for each field are in its comment.
//
// Check it:  cargo run -- check seeded_random
// Stuck?     cargo run -- hint seeded_random

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Paid,
    Shipped,
    Returned,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Order {
    /// A valid v4 id, made from random numbers of OUR generator.
    pub id: Uuid,
    /// One of `CUSTOMERS`.
    pub customer: &'static str,
    /// Later than the order before it: by 1 second up to 1 hour. The first one
    /// is that much later than `start`.
    pub created: DateTime<Utc>,
    /// From 1.00 to 500.00, always with two decimal places.
    pub total: Decimal,
    /// About 70 % paid, 25 % shipped and 5 % returned.
    pub status: Status,
}

pub const CUSTOMERS: [&str; 5] = ["Ada", "Grace", "Linus", "Margaret", "Ken"];

/// Makes `count` orders. The same seed gives the same orders, and more orders
/// only add to the end: the first 10 of 100 are the same as with a count of 10.
pub fn generate(seed: u64, start: DateTime<Utc>, count: usize) -> Vec<Order> {
    todo!("make {count} orders after {start} with the seed {seed}")
}
