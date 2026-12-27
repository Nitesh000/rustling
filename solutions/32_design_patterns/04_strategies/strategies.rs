// strategies: Rules that can be exchanged (one possible solution)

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

impl Discount for PercentOff {
    fn saving(&self, cart: &[Item]) -> u64 {
        let total = total(cart);
        if total >= self.from_total { total * self.percent / 100 } else { 0 }
    }
}

/// "Take 3, pay 2": of every `take` pieces of an item, one is free.
///
/// # Panics
/// If `take` is 0.
pub fn one_free_of(take: u64) -> impl Discount {
    assert!(take > 0, "0 pieces are never enough for a free one");
    // `move` puts `take` into the closure. Rounding down happens per item: two
    // cups and one plate are not three equal pieces.
    move |cart: &[Item]| cart.iter().map(|item| item.count / take * item.cents).sum()
}

#[derive(Debug, PartialEq)]
pub struct Offer {
    /// The name of the rule, or `None` if nothing is saved.
    pub rule: Option<String>,
    pub cents: u64,
}

#[derive(Default)]
pub struct PriceList {
    // `dyn`, because every rule is a different type.
    rules: Vec<(String, Box<dyn Discount>)>,
}

impl PriceList {
    /// Adds a rule. This way the calls can be chained.
    pub fn with(mut self, name: &str, rule: impl Discount + 'static) -> Self {
        self.rules.push((name.to_string(), Box::new(rule)));
        self
    }

    /// The best price. Discounts are not combined. If two rules save the same,
    /// the one that was added first wins. A faulty rule that saves more than
    /// the total must not lead to a price below 0.
    pub fn offer(&self, cart: &[Item]) -> Offer {
        let mut best = Offer { rule: None, cents: total(cart) };
        for (name, rule) in &self.rules {
            let cents = total(cart).saturating_sub(rule.saving(cart));
            // `<` and not `<=`: the first of two equal rules stays. (The iterator
            // method `min_by_key` does the same, but `max_by_key` takes the last.)
            if cents < best.cents {
                best = Offer { rule: Some(name.clone()), cents };
            }
        }
        best
    }
}
