// Nothing but the macros is imported, as in most programs that use a crate.
use macro_hygiene::{half_price, larger, strings, with_tax};

/// Returns 100, 200, 300, ... like prices that come from a queue.
fn price_queue() -> impl FnMut() -> u32 {
    let mut last = 0;
    move || {
        last += 100;
        last
    }
}

#[test]
fn larger_runs_each_argument_once() {
    let mut next = price_queue();
    assert_eq!(larger!(next(), 50), 100, "`next()` ran twice, and a price got lost");
    assert_eq!(larger!(5000, next()), 5000);
    assert_eq!(next(), 300);
}

#[test]
fn larger_works_with_values_that_cannot_be_copied() {
    let winner = larger!("ana".to_string(), "ben".to_string());
    assert_eq!(winner, "ben");
}

#[test]
fn with_tax_runs_its_argument_once() {
    let mut next = price_queue();
    assert_eq!(with_tax!(next()), 119, "price 100 and its tax");
    assert_eq!(next(), 200);
}

#[test]
fn results_can_be_part_of_a_bigger_expression() {
    assert_eq!(with_tax!(100) * 2, 238);
    assert_eq!(half_price!(100 + 300), 200, "half of everything");
}

/// This crate has names of its own.
mod busy_caller {
    #![allow(dead_code)]
    struct Vec;
    struct String;
    trait ToString {}
    mod price {}
    mod std {}

    #[test]
    fn macros_do_not_mix_up_names() {
        let list = macro_hygiene::strings!["a", 'b', 3];
        assert_eq!(list, ["a", "b", "3"]);
        assert_eq!(macro_hygiene::with_tax!(200), 238);
        assert_eq!(macro_hygiene::half_price!(200), 100);
    }
}

#[test]
fn the_variable_of_the_macro_is_invisible() {
    let list = "mine";
    assert_eq!(strings![list, "yours"], ["mine", "yours"], "this is hygiene");
}
