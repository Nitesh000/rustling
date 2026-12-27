pub fn revenue(sales: &[u64]) -> u64 {
    sales.iter().map(|&cents| pricing::with_tax(cents)).sum()
}

#[test]
fn report_adds_up_the_sales() {
    assert_eq!(revenue(&[100, 200]), 357);
}
