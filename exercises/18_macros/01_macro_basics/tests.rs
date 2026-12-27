use std::cell::Cell;
use std::time::Duration;

use macro_basics::{ensure, span};

#[test]
fn spans_are_readable() {
    assert_eq!(span!(10 s), Duration::from_secs(10));
    assert_eq!(span!(5 min), Duration::from_secs(300));
    assert_eq!(span!(2 h), Duration::from_secs(7200));
}

fn buy_ticket(age: u32) -> Result<&'static str, String> {
    ensure!(age >= 18);
    Ok("ticket")
}

#[test]
fn ensure_shows_the_condition() {
    assert_eq!(buy_ticket(18), Ok("ticket"));
    assert_eq!(buy_ticket(7), Err("check failed: age >= 18".to_string()));
}

fn seat(row: u32, last: u32) -> Result<u32, String> {
    ensure!(row > 0, "rows start at 1");
    ensure!(row <= last, "row {} is behind the last row {last}", row);
    Ok(row)
}

#[test]
fn ensure_takes_a_message() {
    assert_eq!(seat(3, 9), Ok(3));
    assert_eq!(seat(0, 9), Err("rows start at 1".to_string()));
    assert_eq!(seat(12, 9), Err("row 12 is behind the last row 9".to_string()));
}

#[test]
fn the_message_is_built_only_if_needed() {
    let built = Cell::new(0);
    let describe = || {
        built.set(built.get() + 1);
        "a slow description"
    };
    let check = |ok: bool| -> Result<(), String> {
        ensure!(ok, "{}", describe());
        Ok(())
    };
    assert_eq!(check(true), Ok(()));
    assert_eq!(built.get(), 0, "nothing failed, so nobody needs the message");
    assert_eq!(check(false), Err("a slow description".to_string()));
}

#[test]
fn the_whole_condition_is_negated() {
    fn either(a: bool, b: bool) -> Result<(), String> {
        ensure!(a || b);
        Ok(())
    }
    assert_eq!(either(true, true), Ok(()));
    assert_eq!(either(false, false), Err("check failed: a || b".to_string()));
}
