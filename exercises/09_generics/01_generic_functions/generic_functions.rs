// generic_functions: Write it once
//
// These functions work, but there are two copies of everything. A generic
// function has a placeholder for a type. The caller decides what `T` is:
//
//     fn first<T>(items: &[T]) -> &T { &items[0] }
//
//     first(&[1, 2])       // T is i32
//     first(&["a", "b"])   // T is &str
//
// Copies are dangerous: somebody repairs one of them and forgets the other.
// That has happened here too.
//
// YOUR TASK: replace the two page functions with one generic function `page`,
// and the two "last" functions with one generic function `last_or`. They must
// work for every type, also for types that can't be copied or printed.
//
// Check it:  cargo run -- check generic_functions
// Stuck?     cargo run -- hint generic_functions

/// Returns page `number` of a long list. Pages start at 0 and have `size`
/// elements. The last page can be shorter, and pages behind it are empty.
pub fn page_of_ids(items: &[u32], number: usize, size: usize) -> &[u32] {
    let start = number.saturating_mul(size).min(items.len());
    let end = start.saturating_add(size).min(items.len());
    &items[start..end]
}

pub fn page_of_names(items: &[String], number: usize, size: usize) -> &[String] {
    let start = number * size;
    let end = start + size;
    &items[start..end]
}

/// Takes the list apart and returns its last element, or `fallback` if the
/// list is empty.
pub fn last_id_or(mut items: Vec<u32>, fallback: u32) -> u32 {
    match items.pop() {
        Some(last) => last,
        None => fallback,
    }
}

pub fn last_name_or(items: Vec<String>, fallback: String) -> String {
    match items.last() {
        Some(last) => last.clone(),
        None => fallback,
    }
}
