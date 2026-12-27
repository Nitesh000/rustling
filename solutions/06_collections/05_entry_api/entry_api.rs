// entry_api: Insert or update (one possible solution)

use std::collections::HashMap;

/// How many votes did each candidate get?
pub fn count_votes(votes: &[&str]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for candidate in votes {
        // `insert` replaced the old count with 1 each time.
        *counts.entry(candidate.to_string()).or_insert(0) += 1;
    }
    counts
}

/// Puts people (name, city) into groups by city. In each group, the names have
/// the same order as in the list.
pub fn by_city(people: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
    // With `or_default`, the compiler has to know the type of the values.
    let mut cities: HashMap<String, Vec<String>> = HashMap::new();
    for (name, city) in people {
        cities.entry(city.to_string()).or_default().push(name.to_string());
    }
    cities
}

/// Returns the text of a page. `load` is slow, so it must run only once for
/// each page. After that the text comes from the cache.
pub fn cached_page(cache: &mut HashMap<u32, String>, page: u32, load: impl Fn(u32) -> String) -> &str {
    // Arguments are calculated before a call. `or_insert(load(page))` loaded
    // the page every time, and then often threw it away.
    cache.entry(page).or_insert_with(|| load(page))
}
