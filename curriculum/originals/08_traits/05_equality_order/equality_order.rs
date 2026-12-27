// equality_order: What derive really does
//
// `derive` writes trait code for you, by simple rules:
//
//     PartialEq, Eq    all fields are equal
//     Hash             all fields go into the hash (HashMap and HashSet use it)
//     PartialOrd, Ord  compare the first field, then the second, and so on.
//                      For enums, the variant that is written first is smallest.
//
// Often that is what you want. If not, you write the trait yourself, and then
// two promises must hold:
//
//     if a == b, then a and b have the same hash
//     partial_cmp(a, b) is always Some(cmp(a, b)), and Equal only if a == b
//
// YOUR TASK: a help desk uses these types. Customers get the same mail twice,
// and urgent tickets wait at the end. Repair the types so that they do what
// their comments say.
//
// Check it:  cargo run -- check equality_order
// Stuck?     cargo run -- hint equality_order

use std::hash::Hash;

/// An email address. Upper and lower case (A-Z, a-z) make no difference:
/// "Ada@Example.com" is the same address as "ada@example.com".
#[derive(Debug, Clone, Hash)]
pub struct Email(pub String);

impl PartialEq for Email {
    fn eq(&self, other: &Email) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Email {}

/// Urgent is greater than normal, and normal is greater than low.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Urgent,
    Normal,
    Low,
}

/// The greatest ticket is the one to work on next: the highest priority wins.
/// With the same priority, the ticket that has waited longer is greater.
/// With the same waiting time, the title decides, so that the order is clear.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ticket {
    pub title: String,
    pub priority: Priority,
    pub waiting_days: u32,
}
