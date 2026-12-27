// Don't read on before you have answered: the answers are in here.
use ownership_quiz::*;

#[track_caller]
fn check(number: u32, answer: &str, right: &str, think: &str) {
    let known = ["ok", "moved", "borrowed", "too short"];
    assert!(
        known.contains(&answer),
        "piece {number}: please write \"ok\", \"moved\", \"borrowed\" or \"too short\" (it says {answer:?})"
    );
    assert!(
        answer == right,
        "piece {number}: it is not {answer:?}. {think}"
    );
}

#[test]
fn piece_1() {
    check(1, PIECE_1, "ok", "What does `=` do with a number?");
}

#[test]
fn piece_2() {
    check(
        2,
        PIECE_2,
        "moved",
        "The compiler doesn't run your code, and it doesn't use the value of `hungry`. It looks at both ways through the `if`.",
    );
}

#[test]
fn piece_3() {
    check(
        3,
        PIECE_3,
        "ok",
        "The soup is gone, but what does `lunch` own when it is printed?",
    );
}

#[test]
fn piece_4() {
    check(
        4,
        PIECE_4,
        "ok",
        "Which line uses `first` and `second` for the last time?",
    );
}

#[test]
fn piece_5() {
    check(
        5,
        PIECE_5,
        "borrowed",
        "`start` points into the text. What happens to it if the text needs a bigger place in memory?",
    );
}

#[test]
fn piece_6() {
    check(
        6,
        PIECE_6,
        "too short",
        "Who owns the soup, and where does this owner go away?",
    );
}

#[test]
fn piece_7() {
    check(
        7,
        PIECE_7,
        "ok",
        "Compare it with piece 6: there is no `&`. Who owns the soup at the end?",
    );
}

#[test]
fn piece_8() {
    check(
        8,
        PIECE_8,
        "borrowed",
        "`lunch` itself isn't used after the move. But somebody is still looking at it.",
    );
}
