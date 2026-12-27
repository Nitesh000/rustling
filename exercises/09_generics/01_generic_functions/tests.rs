use generic_functions::{last_or, page};

/// No Copy, no Clone, no Debug, no PartialEq.
struct Passport {
    number: u32,
}

#[test]
fn page_works_for_numbers_and_text() {
    assert_eq!(page(&[1, 2, 3, 4, 5], 0, 2), [1, 2]);
    assert_eq!(page(&[1, 2, 3, 4, 5], 1, 2), [3, 4]);
    let names = ["Ada".to_string(), "Bob".to_string()];
    assert_eq!(page(&names, 0, 1), ["Ada"]);
}

#[test]
fn the_last_page_can_be_short() {
    assert_eq!(page(&["a", "b", "c"], 1, 2), ["c"]);
}

#[test]
fn pages_behind_the_end_are_empty() {
    assert!(page(&[1, 2, 3], 3, 1).is_empty());
    assert!(page(&['x'], 50, 10).is_empty(), "users can type any page number into the address bar");
    assert!(page(&[1.5], usize::MAX, 10).is_empty(), "the calculation must not overflow");
    assert!(page::<u8>(&[], 0, 10).is_empty());
}

#[test]
fn page_demands_nothing_from_the_type() {
    let passports = [Passport { number: 7 }, Passport { number: 8 }];
    let second = page(&passports, 1, 1);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].number, 8);
}

#[test]
fn last_or_moves_the_element_out() {
    assert_eq!(last_or(vec![1, 2, 3], 0), 3);
    assert_eq!(last_or(vec![], "nobody".to_string()), "nobody");
    let passport = last_or(vec![Passport { number: 7 }], Passport { number: 0 });
    assert_eq!(passport.number, 7);
}
