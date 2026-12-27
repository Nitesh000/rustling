use itertools_tour::{by_customer, page_ranges, phases, top_words};

#[test]
fn groups_all_orders_of_a_customer() {
    let got = by_customer(&[("ada", 5), ("bob", 7), ("ada", 1), ("ada", 5)]);
    assert_eq!(got.len(), 2);
    assert_eq!(got["ada"], [5, 1, 5], "all orders of ada, also those that aren't neighbours");
    assert_eq!(got["bob"], [7]);
}

#[test]
fn most_frequent_words_first() {
    let words = ["to", "be", "or", "not", "to", "be", "that", "is", "to"];
    assert_eq!(top_words(&words, 2), [("to", 3), ("be", 2)]);
}

#[test]
fn a_tie_is_alphabetical() {
    // A HashMap has a random order, so without a rule this would fail sometimes.
    let words = ["f", "c", "a", "e", "b", "d", "z", "z"];
    let want = [("z", 2), ("a", 1), ("b", 1), ("c", 1), ("d", 1)];
    assert_eq!(top_words(&words, 5), want, "equal counts are sorted by the word");
    assert_eq!(top_words(&["x"], 10), [("x", 1)], "fewer words than asked for");
}

#[test]
fn phases_keep_their_order() {
    assert_eq!(
        phases(&["up", "up", "down", "up"]),
        [("up", 2), ("down", 1), ("up", 1)],
        "the second `up` phase is a phase of its own"
    );
    assert_eq!(phases(&[]), []);
}

#[test]
fn ranges_of_pages() {
    assert_eq!(page_ranges(&[1, 2, 3, 5, 7, 8]), "1-3, 5, 7-8");
    assert_eq!(page_ranges(&[4]), "4", "not \"4-4\"");
    assert_eq!(page_ranges(&[]), "");
}

#[test]
fn ranges_of_messy_pages() {
    assert_eq!(page_ranges(&[8, 2, 1, 2, 7, 2, 3]), "1-3, 7-8", "unsorted and with duplicates");
    assert_eq!(page_ranges(&[u32::MAX, u32::MAX - 1, 0]), format!("0, {}-{}", u32::MAX - 1, u32::MAX));
}
