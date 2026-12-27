// small_vectors: Short lists without the heap
//
// A web server splits the path of every request into its parts. Almost all
// paths have fewer than 8 parts, but a `Vec` asks for memory even for one. A
// `SmallVec` keeps the first few elements inside itself:
//
//     use smallvec::SmallVec;
//     let mut list: SmallVec<[u32; 4]> = SmallVec::new();
//     list.push(1);          // no allocation up to 4 elements
//     list.spilled()         // false. With the 5th everything moves to the heap.
//
// Mostly you use it like a `Vec`. The price: the value itself is bigger, and
// moving it copies all of it. So keep the number small, and measure.
//
// YOUR TASK: parse and match paths without any allocation, as long as a path
// has at most 8 parts. Longer paths must still work.
//
// Check it:  cargo run -- check small_vectors
// Stuck?     cargo run -- hint small_vectors

/// The parts of a path.
pub type Parts<'a> = Vec<&'a str>;

/// `/users/7/` has the parts `users` and `7`. Empty parts don't count.
pub fn parts(path: &str) -> Parts<'_> {
    path.split('/').filter(|part| !part.is_empty()).collect()
}

/// Compares a path with a pattern such as `/users/{id}/orders/{order}` and
/// returns the values for the places in braces, in order. `None` if the path
/// doesn't fit.
pub fn match_path<'a>(pattern: &str, path: &'a str) -> Option<Parts<'a>> {
    let pattern = parts(&pattern.to_string()).iter().map(|part| part.to_string()).collect::<Vec<_>>();
    let path = parts(path);
    if pattern.len() != path.len() {
        return None;
    }
    let mut values = Vec::new();
    for (expected, actual) in pattern.iter().zip(path) {
        if expected.starts_with('{') && expected.ends_with('}') {
            values.push(actual);
        } else if *expected != actual.to_string() {
            return None;
        }
    }
    Some(values)
}
