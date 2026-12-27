use define_traits::{Book, Parking, Priced, receipt_line};

fn dune() -> Book {
    Book { title: "Dune".to_string(), cents: 999 }
}

/// A type that define_traits.rs has never heard of.
struct Coffee;

impl Priced for Coffee {
    fn label(&self) -> String {
        "Coffee".to_string()
    }
    fn price_cents(&self) -> u32 {
        250
    }
}

#[test]
fn a_book_has_its_own_title_and_price() {
    assert_eq!(dune().label(), "Dune");
    assert_eq!(dune().price_cents(), 999);
}

#[test]
fn every_started_hour_of_parking_is_paid() {
    for (minutes, cents) in [(0, 0), (1, 200), (59, 200), (60, 200), (61, 400), (120, 400), (121, 600)] {
        assert_eq!(Parking { minutes }.price_cents(), cents, "price of {minutes} minutes: 200 cents per started hour");
    }
    assert_eq!(Parking { minutes: 90 }.label(), "Parking (90 min)");
}

#[test]
fn receipt_line_works_for_every_priced_type() {
    assert_eq!(receipt_line(&dune()), "Dune: 999");
    assert_eq!(receipt_line(&Parking { minutes: 90 }), "Parking (90 min): 400");
    assert_eq!(receipt_line(&Coffee), "Coffee: 250", "types that are added later must work too");
}
