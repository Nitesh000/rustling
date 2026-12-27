// domain_types: Parse, don't validate (one possible solution)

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
        use InvalidOrder::{Missing, Unexpected};
        // Matching all three together makes the compiler ask for every case.
        let status = match (row.status.as_str(), row.payment, row.tracking) {
            ("open", None, None) => Status::Open,
            ("paid", Some(payment), None) => Status::Paid { payment },
            ("shipped", Some(payment), Some(tracking)) => Status::Shipped { payment, tracking },
            ("open", Some(_), _) => return Err(Unexpected("payment")),
            ("paid" | "shipped", None, _) => return Err(Missing("payment")),
            ("open" | "paid", _, Some(_)) => return Err(Unexpected("tracking")),
            ("shipped", _, None) => return Err(Missing("tracking")),
            _ => return Err(InvalidOrder::UnknownStatus(row.status)),
        };
        let mut lines = row.lines.into_iter().enumerate().map(|(number, line)| line.parse().ok_or(InvalidOrder::BadLine(number)));
        let first = lines.next().ok_or(InvalidOrder::NoLines)??;
        let rest = lines.collect::<Result<_, _>>()?;
        Ok(Order { id: row.id, status, lines: Lines { first, rest } })
    }
}

impl LineRow {
    /// `None` for an impossible number. Only the caller knows which line it is.
    fn parse(self) -> Option<Line> {
        // `try_from` instead of `as`: with `as`, -1 becomes 4294967295.
        let count = std::num::NonZeroU32::new(u32::try_from(self.count).ok()?)?;
        let cents = u32::try_from(self.cents).ok()?;
        Some(Line { product: self.product, count, cents })
    }
}

impl Lines {
    pub fn iter(&self) -> impl Iterator<Item = &Line> {
        std::iter::once(&self.first).chain(&self.rest)
    }
}

impl Order {
    pub fn total(&self) -> u64 {
        self.lines.iter().map(|line| u64::from(line.count.get()) * u64::from(line.cents)).sum()
    }

    /// The line with the highest price per piece. The first one, if several
    /// have the same price. There is always one, so this is no `Option`.
    pub fn most_expensive(&self) -> &Line {
        // Starting with `first` needs no `unwrap`: the type knows it exists.
        self.lines.rest.iter().fold(&self.lines.first, |best, line| if line.cents > best.cents { line } else { best })
    }

    /// The payment that has to go back if the order is cancelled. What is
    /// shipped can't be cancelled, and an open order has no payment.
    pub fn refund(&self) -> Option<u64> {
        match self.status {
            Status::Paid { payment } => Some(payment),
            Status::Open | Status::Shipped { .. } => None,
        }
    }
}
