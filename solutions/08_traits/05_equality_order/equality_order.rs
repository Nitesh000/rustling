// equality_order: What derive really does (one possible solution)

use std::hash::{Hash, Hasher};

/// An email address. Upper and lower case (A-Z, a-z) make no difference:
/// "Ada@Example.com" is the same address as "ada@example.com".
#[derive(Debug, Clone)]
pub struct Email(pub String);

impl PartialEq for Email {
    fn eq(&self, other: &Email) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Email {}

// If you write `PartialEq` by hand, you nearly always need to write `Hash` by
// hand too. `cargo clippy` reports the mix of the two.
impl Hash for Email {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_ascii_lowercase().hash(state);
    }
}

/// Urgent is greater than normal, and normal is greater than low.
// For an enum, the order of the variants is the order of the values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    Urgent,
}

/// The greatest ticket is the one to work on next: the highest priority wins.
/// With the same priority, the ticket that has waited longer is greater.
/// With the same waiting time, the title decides, so that the order is clear.
// The fields are in the order in which they are compared. Writing `Ord` by hand
// is the other good solution, and safer if somebody might sort the fields.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ticket {
    pub priority: Priority,
    pub waiting_days: u32,
    pub title: String,
}
