/// Adds 19 percent tax.
pub fn with_tax(cents: u64) -> u64 {
    cents * 119 / 100
}

#[test]
fn pricing_adds_the_tax() {
    assert_eq!(with_tax(1000), 1190);
}
