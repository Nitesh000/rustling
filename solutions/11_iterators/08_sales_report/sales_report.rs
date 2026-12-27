// sales_report: From raw lines to a report (one possible solution)

use std::cmp::Reverse;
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
    // First the numbers, then skipping: so the numbers match the file.
    (1..)
        .zip(csv.lines())
        .skip(1)
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(number, line)| parse_line(line).ok_or_else(|| BadLine { number, text: line.to_string() }))
        .collect()
}

/// A small function of its own can use `?`, and keeps the chain above short.
fn parse_line(line: &str) -> Option<Sale<'_>> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    // The pattern only fits exactly four fields.
    let [day, product, quantity, cents] = fields[..] else {
        return None;
    };
    Some(Sale { day, product, quantity: quantity.parse().ok()?, cents: cents.parse().ok()? })
}

/// Adds up the revenue of all sales with the same key. Products and days need
/// the same work, only the key is different.
fn revenue_by<'a>(sales: &[Sale<'a>], key: impl Fn(&Sale<'a>) -> &'a str) -> BTreeMap<&'a str, u64> {
    sales.iter().fold(BTreeMap::new(), |mut sums, sale| {
        *sums.entry(key(sale)).or_insert(0) += sale.revenue();
        sums
    })
}

/// The revenue of every product.
pub fn revenue_by_product<'a>(sales: &[Sale<'a>]) -> BTreeMap<&'a str, u64> {
    revenue_by(sales, |sale| sale.product)
}

/// The `n` products with the highest revenue, best first. If two are equal, the
/// one that comes first in the alphabet is first.
pub fn top_products<'a>(sales: &[Sale<'a>], n: usize) -> Vec<(&'a str, u64)> {
    let mut products: Vec<_> = revenue_by_product(sales).into_iter().collect();
    // `Reverse` turns only the revenue around, and the name stays normal.
    products.sort_by_key(|&(name, revenue)| (Reverse(revenue), name));
    products.truncate(n);
    products
}

/// The day with the highest revenue. If two are equal, the earlier one. Days
/// are written so that the alphabet is also the order in time.
pub fn best_day<'a>(sales: &[Sale<'a>]) -> Option<(&'a str, u64)> {
    // With the day reversed inside the key, the earlier day is the greater one.
    revenue_by(sales, |sale| sale.day).into_iter().max_by_key(|&(day, revenue)| (revenue, Reverse(day)))
}

fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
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
    let Some((day, day_revenue)) = best_day(sales) else {
        return "No sales".to_string();
    };
    let total = sales.iter().map(Sale::revenue).sum();

    let mut lines = vec![format!("Total: {}", money(total)), format!("Best day: {day} ({})", money(day_revenue))];
    let top = top_products(sales, 3);
    lines.extend((1..).zip(top).map(|(place, (name, revenue))| format!("{place}. {name} {}", money(revenue))));
    lines.join("\n")
}
