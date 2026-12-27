// panic_or_result: Whose fault is it?
//
// Rust has two ways to say "this went wrong":
//
//     panic!("...")     stops the program (or at least this thread)
//     Err(...)          a normal value: the caller decides what to do
//
// Ask whose fault it is. Wrong input from outside, such as a typo of a user or
// a broken file, will happen. Return a `Result`. But if the program itself
// breaks a rule, that is a bug. Then a panic with a clear message is right:
// going on with nonsense would hide the bug.
//
//     fn half(n: u32) -> Result<u32, String> {
//         if n % 2 == 0 { Ok(n / 2) } else { Err(format!("{n} is odd")) }
//     }
//
// YOUR TASK: repair the three functions, so that they do what their comments
// say. One of them hides a bug, and the other two crash because of a typo.
//
// Check it:  cargo run -- check panic_or_result
// Stuck?     cargo run -- hint panic_or_result

/// Reads the age that a user typed into a form. Spaces around it are fine.
/// The error for anything else is `"<input>" is not a valid age`, with the
/// text as the user typed it. Nobody is older than 150.
pub fn parse_age(input: &str) -> Result<u8, String> {
    let age: u8 = input.trim().parse().unwrap();
    Ok(age)
}

/// Reads a size such as "80x24" from a settings file: columns and rows.
/// The error is `"<input>" is not a size like 80x24`.
pub fn parse_size(input: &str) -> Result<(u16, u16), String> {
    let (columns, rows) = input.split_once('x').expect("a size contains an x");
    Ok((columns.parse().unwrap(), rows.parse().unwrap()))
}

/// The number of pages for a list. `per_page` comes from our own code, never
/// from a user.
///
/// # Panics
///
/// Panics if `per_page` is 0. The message contains "per_page".
pub fn page_count(items: usize, per_page: usize) -> usize {
    if per_page == 0 {
        return 0;
    }
    items.div_ceil(per_page)
}
