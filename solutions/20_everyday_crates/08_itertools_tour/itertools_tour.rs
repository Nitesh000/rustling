// itertools_tour: More tools for iterators (one possible solution)

use std::cmp::Reverse;
use std::collections::HashMap;

use itertools::Itertools;

/// All amounts of each customer, in the order of the input.
pub fn by_customer<'a>(orders: &[(&'a str, u32)]) -> HashMap<&'a str, Vec<u32>> {
    orders.iter().copied().into_group_map()
}

/// The `n` most frequent words, the most frequent first. Words with the same
/// count are in alphabetical order.
pub fn top_words<'a>(words: &[&'a str], n: usize) -> Vec<(&'a str, usize)> {
    words
        .iter()
        .copied()
        .counts()
        .into_iter()
        // `Reverse` turns only the count around, the words stay ascending.
        .sorted_by_key(|&(word, count)| (Reverse(count), word))
        .take(n)
        .collect()
}

/// How long a server was in each state. The measurements come once per minute:
/// "up up down up" gives [("up", 2), ("down", 1), ("up", 1)].
pub fn phases<'a>(states: &[&'a str]) -> Vec<(&'a str, usize)> {
    // Here "only neighbours" is exactly what we want. The std method on slices
    // does it as well, without a key: `states.chunk_by(|a, b| a == b)`.
    states.iter().copied().dedup_with_count().map(|(n, state)| (state, n)).collect()
}

/// Page numbers as in a print dialog: [1, 2, 3, 5, 7, 8] gives "1-3, 5, 7-8".
/// The input may be unsorted and contain a page twice.
pub fn page_ranges(pages: &[u32]) -> String {
    pages
        .iter()
        .copied()
        .sorted()
        .dedup()
        // Every page starts as a range of its own, and neighbours melt together.
        // `Err` means "these two stay apart".
        .map(|page| (page, page))
        .coalesce(|a, b| if a.1 + 1 == b.0 { Ok((a.0, b.1)) } else { Err((a, b)) })
        .map(|(first, last)| if first == last { first.to_string() } else { format!("{first}-{last}") })
        .join(", ")
}
