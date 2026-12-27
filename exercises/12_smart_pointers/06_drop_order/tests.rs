use drop_order::*;

fn check(answer: &str, puzzle: fn(&Log), hint: &str) {
    let log = Log::default();
    puzzle(&log);
    let real = log.into_inner().join(" ");
    let answer = answer.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(answer == real, "{answer:?} is not right. {hint}");
}

#[test]
fn answer_1() {
    check(ANSWER_1, puzzle_1, "\"end\" is written while all three are still alive. Later variables may borrow from earlier ones, so who must go first?");
}

#[test]
fn answer_2() {
    check(ANSWER_2, puzzle_2, "The order of the fields is the one in `struct Car`, not the one in `Car { ... }`.");
}

#[test]
fn answer_3() {
    check(ANSWER_3, puzzle_3, "`let _ = value` keeps nothing. So how long does this value live?");
}

#[test]
fn answer_4() {
    check(ANSWER_4, puzzle_4, "A second `let` with the same name makes a new variable. Does the old one end, or is it only hidden?");
}

#[test]
fn answer_5() {
    check(ANSWER_5, puzzle_5, "Here is only one variable. What happens to the old value when a new one takes its place?");
}

#[test]
fn answer_6() {
    check(ANSWER_6, puzzle_6, "`a` and `c` have moved. Which two variables still own something, and in which order does a vector drop its elements?");
}
