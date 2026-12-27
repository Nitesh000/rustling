// string_building: One buffer for the whole report
//
// `format!` is handy, but every call creates a new `String`. In a loop that
// means thousands of short-lived buffers. And `text = format!("{text}...")`
// copies everything written so far, again and again: twice the rows, four
// times the work.
//
// `write!` puts formatted text straight into a buffer that exists already:
//
//     use std::fmt::Write;
//     let mut out = String::new();
//     write!(out, "{}-{}", 1, 2).unwrap();   // writing to a String can't fail
//
// YOUR TASK: the export is correct but slow. Keep the result exactly the same
// and let it use one growing buffer. The tests count allocations and bytes.
//
// Check it:  cargo run -- check string_building
// Stuck?     cargo run -- hint string_building

pub struct Sale {
    pub id: u32,
    pub product: String,
    pub cents: u64,
}

/// The sales as CSV text, with a header line.
pub fn to_csv(sales: &[Sale]) -> String {
    let mut out = String::from("id,product,price\n");
    for sale in sales {
        let price = format!("{}.{:02}", sale.cents / 100, sale.cents % 100);
        let columns = vec![sale.id.to_string(), quote(&sale.product), price];
        out = format!("{out}{}\n", columns.join(","));
    }
    out
}

/// Text with a comma, a quote or a line break needs quotes around it, and
/// quotes inside are doubled: `say "hi"` becomes `"say ""hi"""`.
fn quote(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        let doubled = text.replace('"', "\"\"");
        format!("\"{doubled}\"")
    } else {
        text.to_string()
    }
}
