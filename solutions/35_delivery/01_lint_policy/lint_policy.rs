// lint_policy: A reviewer that never gets tired (one possible solution)

// The policy of this team. Don't change it.
#![warn(clippy::unwrap_used, clippy::cast_possible_truncation)]
#![warn(clippy::allow_attributes, clippy::allow_attributes_without_reason)]

/// The port in a settings file. None if it isn't a number from 0 to 65535.
pub fn parse_port(text: &str) -> Option<u16> {
    // `as u16` cuts bits off: 65616 became port 80. Parsing the right type
    // refuses it, and `ok` replaces a crash because of a typo in a file.
    text.trim().parse().ok()
}

/// The first word of a line, or "" if there is none.
pub fn first_word(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or_default()
}

/// How many of the measured times are above the limit.
pub fn count_slow(times_ms: &[u32], limit_ms: u32) -> usize {
    // A slice also accepts arrays and parts of a Vec.
    times_ms.iter().filter(|&&t| t > limit_ms).count()
}

/// Our partner's program calls this with exactly these parameters.
#[expect(
    clippy::too_many_arguments,
    reason = "the signature is fixed by the contract with our partner"
)]
pub fn label(
    id: u32,
    name: &str,
    street: &str,
    zip: &str,
    city: &str,
    country: &str,
    kg: u32,
    fragile: bool,
) -> String {
    let mark = if fragile { " FRAGILE" } else { "" };
    format!("#{id} {name}, {street}, {zip} {city}, {country}, {kg} kg{mark}")
}
