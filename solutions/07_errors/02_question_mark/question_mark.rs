// question_mark: Pass it on (one possible solution)

use std::num::ParseIntError;

/// Adds up the numbers of a text with one number per line. Returns the first
/// error if a line is not a number.
pub fn sum_lines(text: &str) -> Result<u32, ParseIntError> {
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    // The good result needs its `Ok` now.
    Ok(sum)
}

/// The file ending in small letters: "Photo.JPG" gives "jpg". None if the name
/// has no dot.
pub fn ending(file_name: &str) -> Option<String> {
    let (_, ending) = file_name.rsplit_once('.')?;
    Some(ending.to_lowercase())
}

/// Reads "12:45" as minutes since midnight. The errors are "no colon",
/// "bad hours" and "bad minutes". `result.map_err(|_| "text")` replaces an
/// error by another one.
pub fn minutes(time: &str) -> Result<u32, &'static str> {
    // `?` never turns an Option into a Result by itself: a None says nothing
    // about what went wrong, so we have to add that.
    let (h, m) = time.split_once(':').ok_or("no colon")?;
    let h: u32 = h.parse().map_err(|_| "bad hours")?;
    let m: u32 = m.parse().map_err(|_| "bad minutes")?;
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
    let sum = sum_lines(text)?;
    let count = text.lines().count() as u32;
    // `checked_div` returns None for a division by zero.
    Ok(sum.checked_div(count))
}
