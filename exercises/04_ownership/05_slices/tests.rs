use slices::{after_first_word, first_word, without_ends};

#[test]
fn first_word_stops_at_the_space() {
    assert_eq!(first_word("hello big world"), "hello");
    assert_eq!(
        first_word("hello"),
        "hello",
        "no space: the whole text is one word"
    );
    assert_eq!(first_word(""), "", "an empty text has an empty first word");
    assert_eq!(
        first_word(" hello"),
        "",
        "there is nothing before the first space"
    );
}

#[test]
fn after_first_word_starts_behind_the_space() {
    assert_eq!(
        after_first_word("hello big world"),
        "big world",
        "the space itself is left out"
    );
    assert_eq!(
        after_first_word("hello "),
        "",
        "nothing comes after the space"
    );
}

#[test]
fn after_first_word_copes_without_a_space() {
    assert_eq!(
        after_first_word("hello"),
        "",
        "a text without a space has no second part"
    );
    assert_eq!(after_first_word(""), "", "an empty text has no second part");
}

#[test]
fn slices_are_parts_of_the_same_text() {
    let text = String::from("hello world");
    let word = first_word(&text);
    assert_eq!(
        word.as_ptr(),
        text.as_ptr(),
        "a slice points into the text, it is not a copy"
    );
}

#[test]
fn without_ends_keeps_the_middle() {
    assert_eq!(without_ends(&[3, 9, 8, 10]), [9, 8]);
    assert_eq!(without_ends(&[3, 9, 10]), [9]);
}

#[test]
fn without_ends_copes_with_short_lists() {
    let nothing: [i32; 0] = [];
    assert_eq!(without_ends(&[3, 9]), nothing, "two numbers: both are ends");
    assert_eq!(
        without_ends(&[3]),
        nothing,
        "one number: it is the first and the last"
    );
    assert_eq!(without_ends(&nothing), nothing, "an empty list stays empty");
}
