// sales_report: From raw lines to a report (project)
//
// Every company has a job like this: a file with thousands of lines comes in,
// and a short report goes out. Iterators are made for it.
//
//     day,product,quantity,cents
//     2026-03-01,tea,2,350
//     2026-03-01,coffee,1,900
//     2026-03-02,tea,1,350
//
// `cents` is the price of ONE piece. So the first line is worth 700 cents.
//
// YOUR TASK: write the five functions. `Sale` borrows its text from the input,
// so nothing has to be copied.
//
// Check it:  cargo run -- check sales_report
// Stuck?     cargo run -- hint sales_report

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale<'a> {
    pub day: &'a str,
    pub product: &'a str,
    pub quantity: u32,
    pub cents: u32,
}

impl Sale<'_> {
    /// Quantity times price. Two big u32 values still fit into a u64.
    pub fn revenue(&self) -> u64 {
        u64::from(self.quantity) * u64::from(self.cents)
    }
}

/// A line that can't be read, with its number in the file. The header is line 1.
#[derive(Debug, PartialEq, Eq)]
pub struct BadLine {
    pub number: usize,
    pub text: String,
}

/// Reads the whole file. The first line is the header and is skipped, and so are
/// empty lines. Spaces around the four fields don't matter. A line is bad if it
/// doesn't have exactly four fields, or if a number can't be read. The first bad
/// line ends the work.
pub fn parse_sales(csv: &str) -> Result<Vec<Sale<'_>>, BadLine> {
    todo!("read {} lines", csv.lines().count())
}

/// The revenue of every product.
pub fn revenue_by_product<'a>(sales: &[Sale<'a>]) -> BTreeMap<&'a str, u64> {
    todo!("group {} sales", sales.len())
}

/// The `n` products with the highest revenue, best first. If two are equal, the
/// one that comes first in the alphabet is first.
pub fn top_products<'a>(sales: &[Sale<'a>], n: usize) -> Vec<(&'a str, u64)> {
    todo!("the best {n} of {} sales", sales.len())
}

/// The day with the highest revenue. If two are equal, the earlier one. Days
/// are written so that the alphabet is also the order in time.
pub fn best_day<'a>(sales: &[Sale<'a>]) -> Option<(&'a str, u64)> {
    todo!("compare the days of {} sales", sales.len())
}

/// The report: the total, the best day, and the top 3 products.
///
/// ```text
/// Total: 19.50
/// Best day: 2026-03-01 (16.00)
/// 1. tea 10.50
/// 2. coffee 9.00
/// ```
///
/// Lines are separated by '\n', without one at the end. Without any sales the
/// report is only "No sales".
pub fn report(sales: &[Sale]) -> String {
    todo!("write about {} sales", sales.len())
}
