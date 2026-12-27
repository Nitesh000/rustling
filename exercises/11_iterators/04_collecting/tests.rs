use collecting::{basket_total, parse_list, people_by_city, sort_out};
use std::collections::HashMap;

#[test]
fn parse_list_reads_all_numbers() {
    assert_eq!(parse_list("3, 4,5"), Ok(vec![3, 4, 5]));
    assert_eq!(parse_list(" -7 "), Ok(vec![-7]));
}

#[test]
fn parse_list_returns_the_first_error() {
    let error = parse_list("3, four, 99999999999999999999").unwrap_err();
    assert_eq!(error, "four".parse::<i64>().unwrap_err(), "`four` comes first");
    assert!(parse_list("1,,2").is_err(), "an empty part is not a number");
}

#[test]
fn sort_out_keeps_good_and_bad() {
    assert_eq!(sort_out("1,x, 3 , y z"), (vec![1, 3], vec!["x", "y z"]));
    assert_eq!(sort_out("1,2"), (vec![1, 2], vec![]));
}

#[test]
fn a_total_needs_every_price() {
    let prices = HashMap::from([("milk", 120), ("bread", 300)]);
    assert_eq!(basket_total(&prices, &["milk", "bread", "milk"]), Some(540));
    assert_eq!(basket_total(&prices, &["milk", "gold"]), None, "a total without the gold would be wrong, so there is none");
    assert_eq!(basket_total(&prices, &[]), Some(0));
}

#[test]
fn everybody_is_listed_in_their_city() {
    let cities = people_by_city(&[("Mia", "Rome"), ("Ali", "Cairo"), ("Leo", "Rome")]);
    assert_eq!(cities["Rome"], ["Mia", "Leo"], "both live in Rome");
    assert_eq!(cities["Cairo"], ["Ali"]);
    assert_eq!(cities.len(), 2);
}
