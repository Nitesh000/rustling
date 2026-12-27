// small_vectors: Short lists without the heap (one possible solution)

use smallvec::SmallVec;

/// The parts of a path.
// The one place that decides how many parts fit without the heap. 8 texts are
// 128 bytes: fine to move around, and enough for nearly every path.
pub type Parts<'a> = SmallVec<[&'a str; 8]>;

/// `/users/7/` has the parts `users` and `7`. Empty parts don't count.
pub fn parts(path: &str) -> Parts<'_> {
    // `collect` works, because SmallVec implements `FromIterator`.
    path.split('/').filter(|part| !part.is_empty()).collect()
}

/// Compares a path with a pattern such as `/users/{id}/orders/{order}` and
/// returns the values for the places in braces, in order. `None` if the path
/// doesn't fit.
pub fn match_path<'a>(pattern: &str, path: &'a str) -> Option<Parts<'a>> {
    // Borrowed texts are enough for comparing. The copies had no purpose.
    let pattern = parts(pattern);
    let path = parts(path);
    if pattern.len() != path.len() {
        return None;
    }
    let mut values = Parts::new();
    for (expected, actual) in pattern.into_iter().zip(path) {
        if expected.starts_with('{') && expected.ends_with('}') {
            values.push(actual);
        } else if expected != actual {
            return None;
        }
    }
    Some(values)
}
