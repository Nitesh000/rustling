use vectors1::{evens, last_n};

#[test]
fn evens_keeps_the_even_numbers_in_order() {
    assert_eq!(evens(&[1, 2, 3, 4, 6]), [2, 4, 6], "evens(&[1, 2, 3, 4, 6])");
}

#[test]
fn last_n_returns_the_end() {
    assert_eq!(last_n(&[1, 2, 3, 4], 2), [3, 4], "last_n(&[1, 2, 3, 4], 2)");
}

#[test]
fn last_n_copes_with_a_short_list() {
    assert_eq!(last_n(&[1, 2], 5), [1, 2], "asking for more than there is returns everything");
}
