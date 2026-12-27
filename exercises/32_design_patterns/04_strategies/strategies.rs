// strategies: Rules that can be exchanged
//
// The price rules of a shop change every week. If they sit in one long `match`,
// every new rule changes old code. The strategy pattern gives each rule a
// common form. In Rust a rule without own data can simply be a closure:
//
//     type Rule = Box<dyn Fn(u32) -> u32>;
//     let rules: Vec<Rule> = vec![Box::new(|n| n + 1), Box::new(|n| n * 2)];
//
// A trait with a blanket `impl` for closures accepts both: closures for small
// rules, and structs for rules with a name and settings.
//
// YOUR TASK: write the two rules and the price list. It picks the best rule.
// No code outside of a rule may know which rules exist.
//
// Check it:  cargo run -- check strategies
// Stuck?     cargo run -- hint strategies

pub struct Item {
    pub name: String,
    pub cents: u64,
    pub count: u64,
}

/// A price rule: how many cents does the customer save on this cart?
pub trait Discount {
    fn saving(&self, cart: &[Item]) -> u64;
}

/// Every closure of the right form is a rule.
impl<F: Fn(&[Item]) -> u64> Discount for F {
    fn saving(&self, cart: &[Item]) -> u64 {
        self(cart)
    }
}

/// The price of everything, without any discount.
pub fn total(cart: &[Item]) -> u64 {
    cart.iter().map(|item| item.cents * item.count).sum()
}

/// Some percent off, if the total reaches a minimum.
pub struct PercentOff {
    pub percent: u64,
    pub from_total: u64,
}

// TODO: PercentOff is a Discount. Fractions of a cent are dropped.

/// "Take 3, pay 2": of every `take` pieces of an item, one is free.
///
/// # Panics
/// If `take` is 0.
pub fn one_free_of(take: u64) -> impl Discount {
    assert!(take > 0, "0 pieces are never enough for a free one");
    // TODO: return a closure. It still needs `take` when this function is over.
    |_cart: &[Item]| 0
}

#[derive(Debug, PartialEq)]
pub struct Offer {
    /// The name of the rule, or `None` if nothing is saved.
    pub rule: Option<String>,
    pub cents: u64,
}

#[derive(Default)]
pub struct PriceList {
    // TODO: the rules and their names
}

impl PriceList {
    /// Adds a rule. This way the calls can be chained.
    pub fn with(self, name: &str, rule: impl Discount + 'static) -> Self {
        // TODO
        let _ = rule;
        todo!("remember the rule {name}")
    }

    /// The best price. Discounts are not combined. If two rules save the same,
    /// the one that was added first wins. A faulty rule that saves more than
    /// the total must not lead to a price below 0.
    pub fn offer(&self, cart: &[Item]) -> Offer {
        // TODO
        todo!("find the best rule for {} items", cart.len())
    }
}
