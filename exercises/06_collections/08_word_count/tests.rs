use std::collections::HashSet;

use word_count::{Stats, find_word, stats, top_words};

const TEXT: &str = "The start of the art show:\n\
                    art, ART and more \"art\"!\n\
                    \n\
                    Don't start - the show can't start.\n";

fn pairs(list: &[(&str, usize)]) -> Vec<(String, usize)> {
    list.iter().map(|(word, n)| (word.to_string(), *n)).collect()
}

#[test]
fn stats_of_a_text() {
    assert_eq!(
        stats(TEXT),
        Stats { lines: 4, words: 17, different: 9, longest: "start".to_string() },
        "the text was:\n{TEXT}"
    );
}

#[test]
fn stats_of_nothing() {
    let nothing = |lines| Stats { lines, words: 0, different: 0, longest: String::new() };
    assert_eq!(stats(""), nothing(0));
    assert_eq!(stats("- ... -\n"), nothing(1), "signs alone are not words");
}

#[test]
fn the_longest_word_is_measured_in_characters() {
    // "éééé" has 4 characters and 8 bytes.
    assert_eq!(stats("éééé hello").longest, "hello", "count characters, not bytes");
    assert_eq!(stats("Bee ant cat").longest, "bee", "the first of several equally long words");
}

#[test]
fn most_frequent_words() {
    assert_eq!(
        top_words(TEXT, 3, &HashSet::new()),
        pairs(&[("art", 4), ("start", 3), ("the", 3)]),
        "`start` and `the` are equally frequent, so the alphabet decides"
    );
}

#[test]
fn ignored_words_leave_their_place_to_others() {
    let ignore = HashSet::from(["the", "art"]);
    assert_eq!(top_words(TEXT, 2, &ignore), pairs(&[("start", 3), ("show", 2)]));
}

#[test]
fn asking_for_more_words_than_there_are() {
    assert_eq!(top_words("b a", 10, &HashSet::new()), pairs(&[("a", 1), ("b", 1)]));
    assert_eq!(top_words("b a", 0, &HashSet::new()), pairs(&[]));
}

#[test]
fn signs_inside_a_word_stay() {
    assert_eq!(top_words("(Don't!)  well-known", 5, &HashSet::new()), pairs(&[("don't", 1), ("well-known", 1)]));
}

#[test]
fn finds_whole_words() {
    assert_eq!(find_word(TEXT, "art"), [1, 2], "line 4 has \"start\", but not \"art\". Line 2 counts once");
    assert_eq!(find_word(TEXT, "Start"), [1, 4], "big and small letters don't matter");
    assert!(find_word(TEXT, "banana").is_empty());
}
