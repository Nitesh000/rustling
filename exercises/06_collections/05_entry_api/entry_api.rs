// entry_api: Insert or update
//
// "Is the key already there? Then change the value, else insert one." This
// comes up all the time, and `entry` does it with a single lookup:
//
//     *stock.entry("tea").or_insert(0) += 5;
//
// `or_insert(0)` inserts 0 if the key is missing, and returns a `&mut` to the
// value in the map either way. There are two relatives:
//
//     .or_default()             // 0, "", an empty Vec, ...
//     .or_insert_with(|| ...)   // runs the closure only if the key is missing
//
// YOUR TASK: these functions lose data or do too much work. Repair them.
//
// Check it:  cargo run -- check entry_api
// Stuck?     cargo run -- hint entry_api

use std::collections::HashMap;

/// How many votes did each candidate get?
pub fn count_votes(votes: &[&str]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for candidate in votes {
        counts.insert(candidate.to_string(), 1);
    }
    counts
}

/// Puts people (name, city) into groups by city. In each group, the names have
/// the same order as in the list.
pub fn by_city(people: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
    let mut cities = HashMap::new();
    for (name, city) in people {
        cities.insert(city.to_string(), vec![name.to_string()]);
    }
    cities
}

/// Returns the text of a page. `load` is slow, so it must run only once for
/// each page. After that the text comes from the cache.
pub fn cached_page(cache: &mut HashMap<u32, String>, page: u32, load: impl Fn(u32) -> String) -> &str {
    cache.entry(page).or_insert(load(page))
}
