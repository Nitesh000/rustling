use sales_report::{BadLine, Sale, best_day, parse_sales, report, revenue_by_product, top_products};

const FILE: &str = "\
day,product,quantity,cents
2026-03-01,tea,2,350
2026-03-01, coffee ,1,900

2026-03-02,tea,1,350
";

fn sale(day: &'static str, product: &'static str, quantity: u32, cents: u32) -> Sale<'static> {
    Sale { day, product, quantity, cents }
}

fn bad(number: usize, text: &str) -> Result<Vec<Sale<'static>>, BadLine> {
    Err(BadLine { number, text: text.to_string() })
}

#[test]
fn reads_a_good_file() {
    let expected = vec![
        sale("2026-03-01", "tea", 2, 350),
        sale("2026-03-01", "coffee", 1, 900),
        sale("2026-03-02", "tea", 1, 350),
    ];
    assert_eq!(parse_sales(FILE), Ok(expected));
}

#[test]
fn a_file_without_sales_is_fine() {
    assert_eq!(parse_sales("day,product,quantity,cents\n"), Ok(vec![]));
    assert_eq!(parse_sales(""), Ok(vec![]));
}

#[test]
fn the_first_bad_line_is_reported_with_its_number() {
    assert_eq!(parse_sales("header\nd,tea,1,2\n\nd,tea,one,2\nd,tea"), bad(4, "d,tea,one,2"), "the header and empty lines count as lines");
}

#[test]
fn a_line_has_exactly_four_fields() {
    assert_eq!(parse_sales("header\nd,tea,1"), bad(2, "d,tea,1"));
    assert_eq!(parse_sales("header\nd,tea,1,2,3"), bad(2, "d,tea,1,2,3"), "a field too many often means a comma in a name, so all numbers are shifted");
    assert_eq!(parse_sales("header\nd,tea,-1,2"), bad(2, "d,tea,-1,2"));
}

#[test]
fn revenue_is_added_up_per_product() {
    let sales = parse_sales(FILE).unwrap();
    let revenue = revenue_by_product(&sales);
    assert_eq!(revenue.into_iter().collect::<Vec<_>>(), [("coffee", 900), ("tea", 1050)]);
}

#[test]
fn big_numbers_do_not_overflow() {
    let sales = [sale("d", "house", 100_000, 100_000), sale("d", "house", 100_000, 100_000)];
    assert_eq!(revenue_by_product(&sales)["house"], 20_000_000_000);
}

#[test]
fn top_products_are_sorted_by_revenue_then_name() {
    let sales = [sale("d", "pear", 1, 5), sale("d", "fig", 1, 9), sale("d", "apple", 1, 5), sale("d", "kiwi", 1, 1)];
    assert_eq!(top_products(&sales, 3), [("fig", 9), ("apple", 5), ("pear", 5)]);
    assert_eq!(top_products(&sales, 99).len(), 4);
    assert_eq!(top_products(&sales, 0), []);
}

#[test]
fn the_best_day_counts_all_sales_of_the_day() {
    let sales = [sale("2026-03-02", "a", 1, 60), sale("2026-03-01", "a", 1, 100), sale("2026-03-02", "b", 1, 60)];
    assert_eq!(best_day(&sales), Some(("2026-03-02", 120)));
    assert_eq!(best_day(&[]), None);
}

#[test]
fn the_earlier_day_wins_a_tie() {
    let sales = [sale("2026-03-02", "a", 1, 50), sale("2026-03-01", "a", 1, 50), sale("2026-03-03", "a", 1, 50)];
    assert_eq!(best_day(&sales), Some(("2026-03-01", 50)), "`max_by_key` returns the last of several equal maxima");
}

#[test]
fn the_report_looks_right() {
    let sales = parse_sales(FILE).unwrap();
    assert_eq!(report(&sales), "Total: 19.50\nBest day: 2026-03-01 (16.00)\n1. tea 10.50\n2. coffee 9.00");
    assert_eq!(report(&[]), "No sales");
    assert_eq!(report(&[sale("d", "gum", 1, 5)]), "Total: 0.05\nBest day: d (0.05)\n1. gum 0.05");
}

#[test]
fn the_report_shows_three_products_at_most() {
    let sales = [sale("d", "a", 1, 400), sale("d", "b", 1, 300), sale("d", "c", 1, 200), sale("d", "e", 1, 100)];
    assert_eq!(report(&sales), "Total: 10.00\nBest day: d (10.00)\n1. a 4.00\n2. b 3.00\n3. c 2.00");
}
