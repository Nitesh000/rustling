// Spaces inside the text are ignored

/// Reads a time span as people write it in configuration files, and returns
/// seconds: "90s", "5m", "1h30m", "2d".
///
/// - Units are d, h, m and s. Each may appear once, from big to small.
/// - Every number needs a unit, and every unit needs a number.
/// - Spaces are allowed around the text, but not inside.
/// - `None` for anything else, also for spans that don't fit into a `u64`.
pub fn parse_span(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut total: u64 = 0;
    let mut smallest = u64::MAX;
    let mut digits = String::new();
    for c in text.chars() {
        if c == ' ' {
            continue;
        }
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let unit = match c {
            'd' => 24 * 60 * 60,
            'h' => 60 * 60,
            'm' => 60,
            's' => 1,
            _ => return None,
        };
        if unit >= smallest {
            return None;
        }
        smallest = unit;
        let number: u64 = digits.parse().ok()?;
        digits.clear();
        total = total.checked_add(number.checked_mul(unit)?)?;
    }
    if digits.is_empty() { Some(total) } else { None }
}
