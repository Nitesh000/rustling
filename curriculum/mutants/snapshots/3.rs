// The receipt shows the price of one piece, not of all

use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Line {
    pub name: &'static str,
    pub count: u32,
    pub cents: u32,
}

/// A receipt as text, 26 characters wide. It ends with the time of printing.
pub fn receipt(lines: &[Line], discount_cents: u32) -> String {
    let mut out = String::from("====== CORNER  SHOP ======\n");
    let mut total = 0;
    for line in lines {
        let price = line.count * line.cents;
        total += price;
        // Names that are too long would push the prices out of their column.
        let name: String = line.name.chars().take(14).collect();
        writeln!(out, "{:>2} x {name:<14} {:>6}", line.count, money(line.cents)).unwrap();
    }
    if discount_cents > 0 {
        writeln!(out, "{:<19} {:>6}", "Discount", format!("-{}", money(discount_cents))).unwrap();
    }
    writeln!(out, "{:<19} {:>6}", "TOTAL", money(total - discount_cents)).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    writeln!(out, "Printed: {now}").unwrap();
    out
}

fn money(cents: u32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
