// lazy_quiz: Who does the work, and when?
//
// Adapters like `map` and `filter` do nothing by themselves. They only describe
// the work. A consumer like `collect`, `sum`, `any` or a `for` loop asks for
// elements, one at a time, and it can stop whenever it likes.
//
// YOUR TASK: read the five puzzles and work out the results in your head. Write
// them into the constants at the top. Leave the puzzles as they are. If an answer
// is wrong, follow one element on its way through the chain, then the next.
//
// Check it:  cargo run -- check lazy_quiz
// Stuck?     cargo run -- hint lazy_quiz

/// What does `puzzle_1` return?
pub const ANSWER_1: u32 = 999;
/// What does `puzzle_2` return?
pub const ANSWER_2: u32 = 999;
/// What does `puzzle_3` return? Write it like this: "f1 m1 f2 ..."
pub const ANSWER_3: &str = "?";
/// What does `puzzle_4` return?
pub const ANSWER_4: u32 = 999;
/// What does `puzzle_5` return?
pub const ANSWER_5: Option<u32> = None;

/// How often is the closure called?
pub fn puzzle_1() -> u32 {
    let mut calls = 0;
    let _doubled = [1, 2, 3].iter().map(|n| {
        calls += 1;
        n * 2
    });
    calls
}

/// How many numbers does the filter look at?
pub fn puzzle_2() -> u32 {
    let mut looked_at = 0;
    let _even: Vec<u32> = (1..=10)
        .filter(|n| {
            looked_at += 1;
            n % 2 == 0
        })
        .take(2)
        .collect();
    looked_at
}

/// In which order do the steps happen? "f2" means: the filter sees 2, and "m2"
/// means: the map sees 2.
pub fn puzzle_3() -> String {
    let log = std::cell::RefCell::new(Vec::new()); // a list that both closures may change
    let _: Vec<u32> = [1, 2, 3]
        .into_iter()
        .filter(|n| {
            log.borrow_mut().push(format!("f{n}"));
            n % 2 == 1
        })
        .map(|n| {
            log.borrow_mut().push(format!("m{n}"));
            n * 10
        })
        .collect();
    log.into_inner().join(" ")
}

/// How many numbers does `any` look at?
pub fn puzzle_4() -> u32 {
    let mut looked_at = 0;
    let _found = [5, 8, 13, 21].iter().any(|&n| {
        looked_at += 1;
        n > 7
    });
    looked_at
}

/// `by_ref` lends the iterator, so that we can go on with it later. `zip` asks
/// its left side first and its right side second. Which ticket comes next?
pub fn puzzle_5() -> Option<u32> {
    let mut tickets = [1, 2, 3, 4, 5].into_iter();
    for (ticket, name) in tickets.by_ref().zip(["Ada", "Bob"]) {
        println!("{name} gets ticket {ticket}");
    }
    tickets.next()
}
