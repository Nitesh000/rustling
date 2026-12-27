// domain_types: Parse, don't validate
//
// `OrderRow` is how an order arrives, as JSON or from a database. It can say
// anything: "paid" without a payment, or an order without items. If the whole
// program works with this type, every function has to check it again, and one of
// them forgets it.
//
// So translate it ONCE, at the border, into types that can't be wrong:
//
//     struct Lines { first: Line, rest: Vec<Line> }     // never empty
//     enum Status { Open, Paid { payment: u64 } }       // paid: has a payment
//
// Behind the border no function needs `if` or `unwrap` for this any more.
//
// YOUR TASK: write the translation, and then the functions of `Order`. Each of
// them works for every order that can exist.
//
// Check it:  cargo run -- check domain_types
// Stuck?     cargo run -- hint domain_types

use serde::Deserialize;

/// How an order arrives.
#[derive(Debug, Clone, Deserialize)]
pub struct OrderRow {
    pub id: u32,
    pub status: String,
    pub payment: Option<u64>,
    pub tracking: Option<String>,
    pub lines: Vec<LineRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LineRow {
    pub product: String,
    pub count: i64,
    pub cents: i64,
}

#[derive(Debug, PartialEq)]
pub enum InvalidOrder {
    NoLines,
    /// A count below 1, or a negative price. With the number of the line,
    /// starting at 0.
    BadLine(usize),
    UnknownStatus(String),
    /// The status needs this field, but it is missing.
    Missing(&'static str),
    /// The status can't have this field.
    Unexpected(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u32,
    pub status: Status,
    pub lines: Lines,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Open,
    Paid { payment: u64 },
    Shipped { payment: u64, tracking: String },
}

/// At least one line.
#[derive(Debug, Clone, PartialEq)]
pub struct Lines {
    pub first: Line,
    pub rest: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub product: String,
    pub count: std::num::NonZeroU32,
    pub cents: u32,
}

impl TryFrom<OrderRow> for Order {
    type Error = InvalidOrder;

    /// The status is "open", "paid" (with payment) or "shipped" (with payment and
    /// tracking). Fields that don't belong to the status are errors too: such
    /// data is damaged, and we want to know. The status is checked before the
    /// lines, and `payment` before `tracking`.
    fn try_from(row: OrderRow) -> Result<Self, InvalidOrder> {
        // TODO
        todo!("translate {row:?}")
    }
}

impl Order {
    pub fn total(&self) -> u64 {
        // TODO
        todo!("add up {:?}", self.lines)
    }

    /// The line with the highest price per piece. The first one, if several
    /// have the same price. There is always one, so this is no `Option`.
    pub fn most_expensive(&self) -> &Line {
        // TODO
        todo!("find it in {:?}", self.lines)
    }

    /// The payment that has to go back if the order is cancelled. What is
    /// shipped can't be cancelled, and an open order has no payment.
    pub fn refund(&self) -> Option<u64> {
        // TODO
        todo!("decide with {:?}", self.status)
    }
}
