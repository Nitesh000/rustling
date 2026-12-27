use closure_kinds::{for_each_line, logged, retry};

#[test]
fn logged_accepts_work_that_can_only_be_done_once() {
    let mut log = Vec::new();
    let message = String::from("order 17");
    // This closure gives its String away. A second call would have nothing left.
    let sent = logged(&mut log, "send", move || message);
    assert_eq!(sent, "order 17");
    assert_eq!(log, ["start send", "end send"]);
}

#[test]
fn retry_accepts_an_action_that_counts() {
    let mut calls = 0;
    let result = retry(5, || {
        calls += 1;
        if calls < 3 { Err("line is busy") } else { Ok(calls) }
    });
    assert_eq!(result, Ok(3));
    assert_eq!(calls, 3, "no more calls after the first success");
}

#[test]
fn retry_gives_up_with_the_last_error() {
    let mut calls = 0;
    let result: Result<(), i32> = retry(3, || {
        calls += 1;
        Err(calls)
    });
    assert_eq!(result, Err(3));
    assert_eq!(calls, 3);

    let mut calls = 0;
    let result: Result<(), i32> = retry(0, || {
        calls += 1;
        Err(calls)
    });
    assert_eq!(result, Err(1), "one chance is the minimum");
}

#[test]
fn for_each_line_accepts_a_closure_that_collects() {
    let mut words = 0;
    let mut lines = Vec::new();
    for_each_line("one two\n\n  \nthree\n", |line| {
        words += line.split_whitespace().count();
        lines.push(line.to_string());
    });
    assert_eq!(words, 3);
    assert_eq!(lines, ["one two", "three"]);
}

#[test]
fn simple_closures_work_everywhere() {
    let answer = || 42;
    assert_eq!(logged(&mut Vec::new(), "think", answer), 42);
    assert_eq!(retry(1, || Ok::<_, ()>(answer())), Ok(42));
    for_each_line("a", |line| assert_eq!(line, "a"));
}
