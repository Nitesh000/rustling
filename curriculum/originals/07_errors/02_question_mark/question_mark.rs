// question_mark: Pass it on
//
// Often a function can't repair an error. It only passes it on to its caller.
// The operator `?` does that:
//
//     let n = text.parse::<u32>()?;
//
// If the result is `Ok(n)`, you get `n` and go on. If it is `Err(e)`, the
// function returns `Err(e)` at once. With an `Option` it works the same way:
// `None` is returned at once. So the function itself has to return a fitting
// type. A mismatch gives the error E0277, which everybody meets sooner or
// later.
//
//     option.ok_or("text")?     // turns None into Err("text") first
//
// YOUR TASK: make it compile, and let all functions do what their comments
// say. You may change return types, but not the tests.
//
// Check it:  cargo run -- check question_mark
// Stuck?     cargo run -- hint question_mark

use std::num::ParseIntError;

/// Adds up the numbers of a text with one number per line. Returns the first
/// error if a line is not a number.
pub fn sum_lines(text: &str) -> u32 {
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    sum
}

/// The file ending in small letters: "Photo.JPG" gives "jpg". None if the name
/// has no dot.
pub fn ending(file_name: &str) -> Option<String> {
    let (_, ending) = file_name.rsplit_once('.').unwrap();
    Some(ending.to_lowercase())
}

/// Reads "12:45" as minutes since midnight. The errors are "no colon",
/// "bad hours" and "bad minutes". `result.map_err(|_| "text")` replaces an
/// error by another one.
pub fn minutes(time: &str) -> Result<u32, &'static str> {
    let (h, m) = time.split_once(':')?;
    let h: u32 = h.parse()?;
    let m: u32 = m.parse()?;
    if h > 23 {
        return Err("bad hours");
    }
    if m > 59 {
        return Err("bad minutes");
    }
    Ok(h * 60 + m)
}

/// The average of the numbers in a text, rounded down. A broken line is an
/// error. A text without lines has no average, which is `Ok(None)`.
pub fn average(text: &str) -> Result<Option<u32>, ParseIntError> {
    let sum = sum_lines(text);
    let count = text.lines().count() as u32;
    Ok(sum.checked_div(count))
}
