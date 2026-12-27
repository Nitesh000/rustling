// lint_policy: A reviewer that never gets tired
//
// `cargo clippy` knows hundreds of mistakes and clumsy patterns. Teams run it
// for every change, with `-D warnings`, so that a warning stops the merge.
// Some useful lints are off by default. A team switches them on for a whole
// crate, like in the block below. In a workspace this goes into Cargo.toml:
//
//     [workspace.lints.clippy]
//     unwrap_used = "deny"
//
// Sometimes a lint is wrong for one place. Then say so, there and with a
// reason: `#[expect(clippy::some_lint, reason = "...")]`. It is better than
// `#[allow]`: when the exception isn't needed any more, `expect` warns.
//
// YOUR TASK: this exercise also runs Clippy. Make it happy without touching the
// policy. In two functions, a lint has found a real bug. And one function has
// to stay as it is, because another company calls it: give it an `#[expect]`.
//
// Check it:  cargo run -- check lint_policy
// Stuck?     cargo run -- hint lint_policy

// The policy of this team. Don't change it.
#![warn(clippy::unwrap_used, clippy::cast_possible_truncation)]
#![warn(clippy::allow_attributes, clippy::allow_attributes_without_reason)]

/// The port in a settings file. None if it isn't a number from 0 to 65535.
pub fn parse_port(text: &str) -> Option<u16> {
    let number: u32 = text.trim().parse().unwrap();
    Some(number as u16)
}

/// The first word of a line, or "" if there is none.
pub fn first_word(line: &str) -> &str {
    return line.split_whitespace().nth(0).unwrap();
}

/// How many of the measured times are above the limit.
pub fn count_slow(times_ms: &Vec<u32>, limit_ms: u32) -> usize {
    let mut count = 0;
    for i in 0..times_ms.len() {
        if times_ms[i] > limit_ms {
            count += 1;
        }
    }
    count
}

/// Our partner's program calls this with exactly these parameters.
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
    let mark = if fragile == true { " FRAGILE" } else { "" };
    format!("#{id} {name}, {street}, {zip} {city}, {country}, {kg} kg{mark}")
}
