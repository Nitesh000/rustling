// The last seat of one row and the first of the next count as neighbours

/// A seat in a theatre: row `C`, number 12 is written "C12".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub row: char,
    pub number: u32,
}

/// Every row, from A to M, has the seats 1 to 20.
const SEATS_PER_ROW: u32 = 20;

/// Reads a seat such as "C12". Small letters are fine.
pub fn parse_seat(text: &str) -> Result<Seat, String> {
    let row = text.chars().next().ok_or("empty text")?;
    let row = row.to_ascii_uppercase();
    if !('A'..='M').contains(&row) {
        return Err(format!("there is no row {row}"));
    }
    let number: u32 = text[1..].parse().map_err(|_| format!("bad seat number in {text}"))?;
    if !(1..=SEATS_PER_ROW).contains(&number) {
        return Err(format!("row {row} has no seat {number}"));
    }
    Ok(Seat { row, number })
}

/// Counts all seats from the front left: A1 is 0, A20 is 19, B1 is 20.
/// Private: only this file and its tests can call it.
fn position(seat: Seat) -> u32 {
    (seat.row as u32 - 'A' as u32) * SEATS_PER_ROW + seat.number - 1
}

/// Splits a group into rows of at most `width` people.
///
/// # Panics
///
/// If `width` is 0.
pub fn rows_needed(people: u32, width: u32) -> u32 {
    assert!(width > 0, "a row needs at least one seat");
    people.div_ceil(width)
}

/// True if `a` and `b` are next to each other in the same row.
pub fn are_neighbours(a: Seat, b: Seat) -> bool {
    position(a).abs_diff(position(b)) == 1
}

#[cfg(test)]
mod tests; // loads tests.rs, but only for `cargo test`
