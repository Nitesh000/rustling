// define_traits: One ability, many types (one possible solution)

pub trait Priced {
    fn label(&self) -> String;
    fn price_cents(&self) -> u32;
}

/// The label is the title.
pub struct Book {
    pub title: String,
    pub cents: u32,
}

/// The label looks like "Parking (90 min)". Every hour that has started costs
/// 200 cents: 0 minutes are free, 60 minutes cost 200 and 61 minutes cost 400.
pub struct Parking {
    pub minutes: u32,
}

impl Priced for Book {
    fn label(&self) -> String {
        // We only borrow the book, so we can't move the title out of it.
        self.title.clone()
    }

    fn price_cents(&self) -> u32 {
        self.cents
    }
}

impl Priced for Parking {
    fn label(&self) -> String {
        format!("Parking ({} min)", self.minutes)
    }

    fn price_cents(&self) -> u32 {
        // Division that rounds up, because a started hour counts in full.
        self.minutes.div_ceil(60) * 200
    }
}

/// Returns the label, a colon, a space and the price in cents: "Dune: 999".
pub fn receipt_line(item: &impl Priced) -> String {
    // Only the methods of `Priced` are available here. That is why the
    // function also works for types that don't exist yet.
    format!("{}: {}", item.label(), item.price_cents())
}
