// macro_basics: Code that writes code
//
// A macro is a list of rules: pattern => replacement. The compiler compares
// what you wrote with each pattern, from top to bottom, and puts the matching
// replacement in its place. This happens before types are checked.
//
//     macro_rules! greet {
//         () => { println!("Hello!") };
//         ($name:expr) => { println!("Hello, {}!", $name) };
//     }
//
// `$name:expr` catches an expression. Others are `ident` (a name), `ty` (a
// type), `literal` (5, "text") and `tt` (any single token). Everything else in
// a pattern has to be there word for word, so `$n:literal min` matches `5 min`.
//
// Use a function whenever you can. Macros are for things that a function can't
// do: a syntax of your own, a `return` out of the CALLER, or showing the code
// of an argument with `stringify!($cond)`.
//
// YOUR TASK: finish the two macros.
//
// Check it:  cargo run -- check macro_basics
// Stuck?     cargo run -- hint macro_basics

/// A readable `Duration`: `span!(10 s)`, `span!(5 min)`, `span!(2 h)`.
#[macro_export]
macro_rules! span {
    ($n:literal s) => {
        std::time::Duration::from_secs($n)
    };
    // TODO: min and h
}

/// Leaves the current function with an `Err(String)` if the condition is false.
///
/// `ensure!(age >= 18)` gives the error "check failed: age >= 18".
/// `ensure!(age >= 18, "too young: {}", age)` gives "too young: 7". The text is
/// built only if it is needed.
#[macro_export]
macro_rules! ensure {
    // TODO: two rules. `$($text:tt)+` catches everything that is left, and
    // `format!($($text)+)` passes it on.
    () => {};
}
