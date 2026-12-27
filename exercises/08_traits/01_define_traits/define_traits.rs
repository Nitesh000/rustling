// define_traits: One ability, many types
//
// A trait is a list of methods that a type promises to have:
//
//     trait Speak { fn speak(&self) -> String; }
//
//     impl Speak for Dog {
//         fn speak(&self) -> String { "Woof".to_string() }
//     }
//
// A function can then ask for the ability instead of one exact type:
//
//     fn twice(animal: &impl Speak) -> String { ... animal.speak() ... }
//
// A shop sells books and parking time. They have different fields, but both
// have a label and a price, so both can go on a receipt.
//
// YOUR TASK: implement `Priced` for `Book` and `Parking`, then write
// `receipt_line`. The comments say what each part has to do.
//
// Check it:  cargo run -- check define_traits
// Stuck?     cargo run -- hint define_traits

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

// TODO: impl Priced for Book

// TODO: impl Priced for Parking

/// Returns the label, a colon, a space and the price in cents: "Dune: 999".
pub fn receipt_line(item: &impl Priced) -> String {
    todo!("one line for {}", item.label())
}
