// itertools_tour: More tools for iterators
//
// `use itertools::Itertools;` adds over a hundred methods to every iterator.
// The ones that you will use most:
//
//     ["a", "b"].iter().join("-")            // "a-b"
//     words.iter().counts()                  // HashMap: how often is each one?
//     pairs.into_iter().into_group_map()     // HashMap: key -> Vec of values
//     items.iter().sorted_by_key(|x| ...)    // sorts in the middle of a chain
//     items.iter().chunk_by(|x| ...)         // groups of neighbours
//     items.iter().coalesce(|a, b| ...)      // melts neighbours together
//
// Careful with `chunk_by`: it only looks at NEIGHBOURS with the same key. To
// put all equal keys together, use `into_group_map`.
//
// YOUR TASK: write the four functions. Each is one chain of a few lines.
//
// Check it:  cargo run -- check itertools_tour
// Stuck?     cargo run -- hint itertools_tour

use std::collections::HashMap;

/// All amounts of each customer, in the order of the input.
pub fn by_customer<'a>(orders: &[(&'a str, u32)]) -> HashMap<&'a str, Vec<u32>> {
    todo!("group {orders:?}")
}

/// The `n` most frequent words, the most frequent first. Words with the same
/// count are in alphabetical order.
pub fn top_words<'a>(words: &[&'a str], n: usize) -> Vec<(&'a str, usize)> {
    todo!("the top {n} of {words:?}")
}

/// How long a server was in each state. The measurements come once per minute:
/// "up up down up" gives [("up", 2), ("down", 1), ("up", 1)].
pub fn phases<'a>(states: &[&'a str]) -> Vec<(&'a str, usize)> {
    todo!("find the phases of {states:?}")
}

/// Page numbers as in a print dialog: [1, 2, 3, 5, 7, 8] gives "1-3, 5, 7-8".
/// The input may be unsorted and contain a page twice.
pub fn page_ranges(pages: &[u32]) -> String {
    todo!("describe {pages:?}")
}
