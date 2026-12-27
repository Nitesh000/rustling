use lazy_quiz::*;

#[test]
fn answer_1() {
    assert!(ANSWER_1 == puzzle_1(), "{ANSWER_1} is not right. `map` describes work. Does anybody ask `_doubled` for an element?");
}

#[test]
fn answer_2() {
    assert!(ANSWER_2 == puzzle_2(), "{ANSWER_2} is not right. `take(2)` stops asking when it has two elements. Which number is the second one that passes?");
}

#[test]
fn answer_3() {
    assert!(ANSWER_3 == puzzle_3(), "{ANSWER_3:?} is not right. An element goes through the whole chain before the next one starts, and the filter throws some away.");
}

#[test]
fn answer_4() {
    assert!(ANSWER_4 == puzzle_4(), "{ANSWER_4} is not right. When does `any` know its answer?");
}

#[test]
fn answer_5() {
    assert!(ANSWER_5 == puzzle_5(), "{ANSWER_5:?} is not right. `zip` only finds out that the names are over after it has asked for the next ticket.");
}
