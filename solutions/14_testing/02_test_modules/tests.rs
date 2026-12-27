// test_modules: Tests next to the code (one possible solution)

use super::*;

fn seat(text: &str) -> Seat {
    parse_seat(text).unwrap()
}

#[test]
fn reads_seats_in_small_letters() -> Result<(), String> {
    assert_eq!(parse_seat("c12")?, Seat { row: 'C', number: 12 });
    Ok(())
}

#[test]
fn accepts_the_first_and_the_last_seat() {
    assert!(parse_seat("A1").is_ok());
    assert!(parse_seat("M20").is_ok());
}

#[test]
fn rejects_what_is_just_outside() {
    // `is_err` alone would also accept an error for the wrong reason.
    assert_eq!(parse_seat("N1").unwrap_err(), "there is no row N");
    assert_eq!(parse_seat("A0").unwrap_err(), "row A has no seat 0");
    assert_eq!(parse_seat("A21").unwrap_err(), "row A has no seat 21");
}

#[test]
fn rejects_text_that_is_no_seat() {
    for text in ["", "A", "7", "A-1", "Ax"] {
        assert!(parse_seat(text).is_err(), "{text:?} was accepted");
    }
}

#[test]
fn positions_continue_in_the_next_row() {
    assert_eq!(position(seat("A1")), 0);
    assert_eq!(position(seat("A20")), 19);
    assert_eq!(position(seat("B1")), 20);
}

#[test]
fn neighbours_sit_side_by_side_in_one_row() {
    assert!(are_neighbours(seat("B4"), seat("B5")));
    assert!(are_neighbours(seat("B5"), seat("B4")));
    assert!(!are_neighbours(seat("B4"), seat("B4")));
    assert!(!are_neighbours(seat("A20"), seat("B1")), "the end of a row has no neighbour in the next");
}

#[test]
fn a_started_row_counts() {
    assert_eq!(rows_needed(0, 5), 0);
    assert_eq!(rows_needed(10, 5), 2);
    assert_eq!(rows_needed(11, 5), 3);
}

// Without `expected`, the panic of a division by zero would pass as well.
#[test]
#[should_panic(expected = "at least one seat")]
fn rows_without_seats_are_refused() {
    rows_needed(10, 0);
}
