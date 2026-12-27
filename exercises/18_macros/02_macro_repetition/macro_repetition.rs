// macro_repetition: Again and again
//
// `$( ... )` with `*` (any number) or `+` (at least one) repeats a part of a
// pattern. A sign in between separates the parts. The replacement repeats in
// the same way, once for each match:
//
//     macro_rules! sum {
//         ($($n:expr),* $(,)?) => { 0 $(+ $n)* };
//     }
//     sum!(1, 2, 3)        // 0 + 1 + 2 + 3
//
// `$(,)?` allows one comma at the end, as Rust does everywhere.
//
// Macros can write whole items, too. That saves you from lists that have to
// agree with each other, for example an enum and the texts for its variants.
//
// YOUR TASK: finish `map!`. Then write `text_enum!`, which gets an enum with a
// text for each variant, and creates
//   - the enum itself, with its attributes and its visibility,
//   - `ALL`, a constant slice with all variants in order,
//   - `as_str(self) -> &'static str`,
//   - `parse(text: &str) -> Option<Self>`.
//
// Check it:  cargo run -- check macro_repetition
// Stuck?     cargo run -- hint macro_repetition

/// `map! { "a" => 1, "b" => 2 }` creates a `HashMap`.
#[macro_export]
macro_rules! map {
    // TODO: any number of pairs, with or without a comma at the end
    ($key:expr => $value:expr) => {
        std::collections::HashMap::from([($key, $value)])
    };
}

/// See the task above and the first lines of tests.rs.
#[macro_export]
macro_rules! text_enum {
    // `$(#[$attr:meta])*` catches the attributes and doc comments.
    ($(#[$attr:meta])* $vis:vis enum $name:ident { /* TODO */ }) => {
        $(#[$attr])*
        $vis enum $name {}
        // TODO: impl $name { ... }
    };
}
