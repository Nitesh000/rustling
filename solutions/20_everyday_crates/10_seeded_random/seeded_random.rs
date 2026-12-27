// seeded_random: A shop full of fake orders (one possible solution)

use chrono::{DateTime, TimeDelta, Utc};
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::{Builder, Uuid};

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
    // StdRng may change its algorithm in a new version of `rand`. If stored
    // data depends on the numbers, name an algorithm, as `rand_chacha` does.
    let mut rng = StdRng::seed_from_u64(seed);
    let mut created = start;
    // Finish one order after the other. "First all ids, then all names" would
    // give other names as soon as the count changes.
    (0..count)
        .map(|_| {
            created += TimeDelta::seconds(rng.random_range(1..=3600));
            Order {
                // Sets the bits for version and variant, the rest is ours.
                id: Builder::from_random_bytes(rng.random()).into_uuid(),
                customer: CUSTOMERS.choose(&mut rng).expect("there are customers"),
                created,
                // Whole cents, and no detour through f64.
                total: Decimal::new(rng.random_range(100..=50_000), 2),
                status: match rng.random_range(0..100) {
                    0..70 => Status::Paid,
                    70..95 => Status::Shipped,
                    _ => Status::Returned,
                },
            }
        })
        .collect()
}
