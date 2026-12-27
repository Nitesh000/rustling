// panic_or_result: Whose fault is it? (one possible solution)

/// Reads the age that a user typed into a form. Spaces around it are fine.
/// The error for anything else is `"<input>" is not a valid age`, with the
/// text as the user typed it. Nobody is older than 150.
pub fn parse_age(input: &str) -> Result<u8, String> {
    match input.trim().parse() {
        Ok(age) if age <= 150 => Ok(age),
        // The number was too big, or it was no number: the same to the user.
        _ => Err(format!("{input:?} is not a valid age")),
    }
}

/// Reads a size such as "80x24" from a settings file: columns and rows.
/// The error is `"<input>" is not a size like 80x24`.
pub fn parse_size(input: &str) -> Result<(u16, u16), String> {
    if let Some((columns, rows)) = input.split_once('x')
        && let (Ok(columns), Ok(rows)) = (columns.parse(), rows.parse())
    {
        return Ok((columns, rows));
    }
    Err(format!("{input:?} is not a size like 80x24"))
}

/// The number of pages for a list. `per_page` comes from our own code, never
/// from a user.
///
/// # Panics
///
/// Panics if `per_page` is 0. The message contains "per_page".
pub fn page_count(items: usize, per_page: usize) -> usize {
    // With 0 as the answer, a list with items looked empty, and nobody would
    // know why. Only our own code can cause this, so there is no Result that
    // every caller would have to handle.
    assert!(per_page > 0, "per_page must be at least 1");
    items.div_ceil(per_page)
}
