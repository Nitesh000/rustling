pub fn price_label(cents: u64) -> String {
    let total = pricing::with_tax(cents);
    format!("{}.{:02}", total / 100, total % 100)
}

#[test]
fn api_formats_the_price() {
    assert_eq!(price_label(500), "5.95");
}
