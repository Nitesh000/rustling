// string_building: One buffer for the whole report (one possible solution)

use std::fmt::Write;

pub struct Sale {
    pub id: u32,
    pub product: String,
    pub cents: u64,
}

/// The sales as CSV text, with a header line.
pub fn to_csv(sales: &[Sale]) -> String {
    // A rough guess is enough. If it is too small, the buffer doubles.
    let mut out = String::with_capacity(sales.len() * 32);
    out.push_str("id,product,price\n");
    for sale in sales {
        write!(out, "{},", sale.id).unwrap();
        push_quoted(&mut out, &sale.product);
        writeln!(out, ",{}.{:02}", sale.cents / 100, sale.cents % 100).unwrap();
    }
    out
}

/// Text with a comma, a quote or a line break needs quotes around it, and
/// quotes inside are doubled: `say "hi"` becomes `"say ""hi"""`.
// Helpers that append to a buffer combine well. Helpers that return a String
// force an allocation on every caller.
fn push_quoted(out: &mut String, text: &str) {
    if !text.contains([',', '"', '\n']) {
        out.push_str(text);
        return;
    }
    out.push('"');
    for (i, part) in text.split('"').enumerate() {
        if i > 0 {
            out.push_str("\"\"");
        }
        out.push_str(part);
    }
    out.push('"');
}
