// money: Every cent counts (one possible solution)

use money::{invoice_total, split, vat};
use rust_decimal::{Decimal, dec};

#[test]
fn half_a_cent_goes_up() {
    // 10 % of 0.25 is 0.025, of 0.35 it is 0.035. "Banker's rounding" would go
    // to the even cent, so only the first one shows the difference.
    assert_eq!(vat(dec!(0.25), dec!(10)), dec!(0.03));
    assert_eq!(vat(dec!(0.35), dec!(10)), dec!(0.04));
}

#[test]
fn less_than_half_a_cent_goes_down() {
    assert_eq!(vat(dec!(0.24), dec!(10)), dec!(0.02));
}

#[test]
fn the_tax_is_rounded_once() {
    // For each line 0.04 of tax would round down to 0.00 three times.
    let lines = [(dec!(0.04), 1), (dec!(0.04), 1), (dec!(0.04), 1)];
    assert_eq!(invoice_total(&lines, dec!(10)), dec!(0.13));
}

#[test]
fn the_number_of_pieces_counts() {
    assert_eq!(invoice_total(&[(dec!(2.50), 4), (dec!(1), 0)], dec!(20)), dec!(12));
    assert_eq!(invoice_total(&[], dec!(20)), dec!(0));
}

#[test]
fn the_first_people_pay_the_extra_cents() {
    // Two extra cents: with only one, "all to the first" looks correct.
    assert_eq!(split(dec!(0.05), 3), [dec!(0.02), dec!(0.02), dec!(0.01)]);
}

#[test]
fn no_cent_is_lost() {
    for people in 1..=30 {
        let shares = split(dec!(100.00), people);
        assert_eq!(shares.len(), people as usize);
        assert_eq!(shares.iter().sum::<Decimal>(), dec!(100), "{people} people");
    }
}

#[test]
fn nobody_shares_nothing() {
    assert_eq!(split(dec!(10), 0), []);
}
