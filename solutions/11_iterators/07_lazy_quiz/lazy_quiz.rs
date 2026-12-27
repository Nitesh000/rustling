// lazy_quiz: Who does the work, and when? (one possible solution)

/// What does `puzzle_1` return?
// Nobody uses `_doubled`, so the closure never runs. The compiler warns about
// a forgotten iterator, unless you put it into a variable as we did here.
pub const ANSWER_1: u32 = 0;
/// What does `puzzle_2` return?
// 1, 2, 3, 4. After 4 there are two even numbers, and `take` stops.
pub const ANSWER_2: u32 = 4;
/// What does `puzzle_3` return? Write it like this: "f1 m1 f2 ..."
// One element at a time goes through the chain. The 2 never reaches `map`.
pub const ANSWER_3: &str = "f1 m1 f2 f3 m3";
/// What does `puzzle_4` return?
// 8 is greater than 7, so the answer is known and the rest doesn't matter.
pub const ANSWER_4: u32 = 2;
/// What does `puzzle_5` return?
// `zip` takes ticket 3, and then finds no third name. Ticket 3 is lost. With
// the names on the left side, `next` would return 3.
pub const ANSWER_5: Option<u32> = Some(4);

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
