// generic_functions: Write it once (one possible solution)

/// Returns page `number` of a long list. Pages start at 0 and have `size`
/// elements. The last page can be shorter, and pages behind it are empty.
// `T` has no conditions, because we only cut the list and never touch an
// element. Fewer conditions mean that more callers can use the function.
pub fn page<T>(items: &[T], number: usize, size: usize) -> &[T] {
    // This is the careful copy. The other one panicked behind the end.
    let start = number.saturating_mul(size).min(items.len());
    let end = start.saturating_add(size).min(items.len());
    &items[start..end]
}

/// Takes the list apart and returns its last element, or `fallback` if the
/// list is empty.
pub fn last_or<T>(mut items: Vec<T>, fallback: T) -> T {
    // `pop` moves the element out, so we don't need `Clone`.
    items.pop().unwrap_or(fallback)
}
