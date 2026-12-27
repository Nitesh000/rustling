// match_numbers: One value, many cases (one possible solution)

fn main() {
    for status in [200, 301, 308, 404, 418, 503, 999] {
        let meaning = match status {
            200..=299 => "ok",
            301 | 308 => "moved",
            // The special case comes before the range that contains it. The
            // other way round, 404 would never get here.
            404 => "not found",
            400..=499 => "your mistake",
            500..=599 => "our mistake",
            _ => "unknown",
        };
        println!("{status}: {meaning}");
    }
}
