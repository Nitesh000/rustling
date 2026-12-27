use elision_quiz::{Answer, Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9};

// The learning effect is bigger if you answer first and look here later.

#[track_caller]
fn check(given: Answer, right: Answer, why: &str) {
    assert!(given != Answer::Todo, "not answered yet");
    assert!(given == right, "{given:?} is not right. {why}");
}

#[test]
fn q1_one_reference_in() {
    check(Q1, Answer::Compiles, "Which rule is about a single lifetime that goes in?");
}

#[test]
fn q2_two_references_in() {
    check(Q2, Answer::Error, "How many lifetimes go in? And does Rust look into the body?");
}

#[test]
fn q3_no_reference_out() {
    check(Q3, Answer::Compiles, "Which reference comes out?");
}

#[test]
fn q4_nothing_in() {
    check(Q4, Answer::Error, "Which lifetime could Rust use here? Nothing goes in.");
}

#[test]
fn q5_method() {
    check(Q5, Answer::Self_, "Read rule 3 again.");
}

#[test]
fn q6_method_that_returns_something_else() {
    check(Q6, Answer::Error, "Rule 3 fills in a lifetime. Does it fit for both results of the `if`?");
}

#[test]
fn q7_result_of_a_local_reader() {
    check(Q7, Answer::Error, "What does the result of `all` borrow from, and how long does that live?");
}

#[test]
fn q8_named_lifetime() {
    check(Q8, Answer::Compiles, "What does `&'a str` stand for in `Reader<'a>`?");
}

#[test]
fn q9_names_decide() {
    check(Q9, Answer::Text, "Where else in the signature is `'a`?");
}
