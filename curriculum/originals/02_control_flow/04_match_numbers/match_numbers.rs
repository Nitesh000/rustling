// match_numbers: One value, many cases
//
// `match` compares a value with patterns, from top to bottom. The first one that
// fits wins, and `match` gives you the value behind its arrow:
//
//     let size = match rooms {
//         1 => "tiny",
//         2 | 3 => "normal",       // 2 or 3
//         4..=9 => "big",          // from 4 to 9
//         _ => "a hotel",          // everything else
//     };
//
// Rust checks that no possible value is forgotten. This saves you from many
// bugs at work, so don't be annoyed when it complains.
//
// YOUR TASK: web servers answer every request with a status number. Repair this
// program, so that it prints
//
//     200: ok
//     301: moved
//     308: moved
//     404: not found
//     418: your mistake
//     503: our mistake
//     999: unknown
//
// Check it:  cargo run -- check match_numbers
// Stuck?     cargo run -- hint match_numbers

fn main() {
    for status in [200, 301, 308, 404, 418, 503, 999] {
        let meaning = match status {
            200..=299 => "ok",
            301 => "moved",
            400..=499 => "your mistake",
            404 => "not found",
            500..=599 => "our mistake",
        };
        println!("{status}: {meaning}");
    }
}
