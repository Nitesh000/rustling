use std::collections::{HashMap, HashSet};

use chrono::{DateTime, TimeDelta, Utc};
use rust_decimal::dec;
use seeded_random::{CUSTOMERS, Order, Status, generate};

fn start() -> DateTime<Utc> {
    "2025-03-01T08:00:00Z".parse().unwrap()
}

fn orders(count: usize) -> Vec<Order> {
    generate(42, start(), count)
}

#[test]
fn the_same_seed_gives_the_same_orders() {
    assert_eq!(orders(50).len(), 50);
    assert_eq!(orders(50), orders(50), "something here doesn't come from the seeded generator");
    assert_eq!(orders(0), []);
}

#[test]
fn another_seed_gives_other_orders() {
    assert_ne!(generate(1, start(), 5), generate(2, start(), 5));
}

#[test]
fn more_orders_only_add_to_the_end() {
    assert_eq!(orders(100)[..10], orders(10), "a bigger test must not change the orders of the small one");
}

#[test]
fn ids_are_real_uuids() {
    let all = orders(2000);
    let ids: HashSet<_> = all.iter().map(|o| o.id).collect();
    assert_eq!(ids.len(), 2000, "every order has its own id");
    for o in &all {
        assert_eq!(o.id.get_version_num(), 4, "{} has the wrong version bits", o.id);
        assert_eq!(o.id.get_variant(), uuid::Variant::RFC4122, "{} has the wrong variant bits", o.id);
    }
}

#[test]
fn time_moves_on() {
    let mut last = start();
    let mut gaps = HashSet::new();
    for o in orders(2000) {
        let gap = o.created - last;
        assert!(
            gap >= TimeDelta::seconds(1) && gap <= TimeDelta::hours(1),
            "{} comes {gap} after {last}",
            o.created
        );
        gaps.insert(gap);
        last = o.created;
    }
    assert!(gaps.len() > 500, "the gaps are random, but there are only {} different ones", gaps.len());
}

#[test]
fn totals_are_real_prices() {
    let all = orders(2000);
    for o in &all {
        assert!((dec!(1)..=dec!(500)).contains(&o.total), "{} is outside of 1.00 to 500.00", o.total);
        assert_eq!(o.total.scale(), 2, "{} must have two decimal places", o.total);
    }
    let average = all.iter().map(|o| o.total).sum::<rust_decimal::Decimal>() / dec!(2000);
    assert!((dec!(220)..dec!(280)).contains(&average), "the average is {average} and should be near 250");
    assert!(all.iter().any(|o| !o.total.fract().is_zero()), "real prices have cents");
}

#[test]
fn statuses_have_different_chances() {
    let mut counts = HashMap::new();
    for o in orders(10_000) {
        *counts.entry(o.status).or_insert(0) += 1;
    }
    let mut check = |status, want: i32| {
        let got = counts.remove(&status).unwrap_or(0);
        assert!((got - want).abs() < 300, "{status:?}: {got} of 10000, expected about {want}");
    };
    check(Status::Paid, 7000);
    check(Status::Shipped, 2500);
    let returned = orders(10_000).iter().filter(|o| o.status == Status::Returned).count();
    assert!((350..650).contains(&returned), "Returned: {returned} of 10000, expected about 500");
}

#[test]
fn every_customer_orders_something() {
    let seen: HashSet<_> = orders(500).iter().map(|o| o.customer).collect();
    assert_eq!(seen, HashSet::from(CUSTOMERS));
}

#[test]
fn can_be_saved_as_json() {
    let json = serde_json::to_value(&orders(1)[0]).unwrap();
    assert!(json["created"].as_str().unwrap().starts_with("2025-03-01T"), "{json}");
    assert!(json["total"].is_string(), "money is a string in JSON, because many languages read numbers as floats");
}
