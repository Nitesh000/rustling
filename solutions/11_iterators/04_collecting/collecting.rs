// collecting: One method, many results (one possible solution)

use std::collections::{BTreeMap, HashMap};
use std::num::ParseIntError;

/// Reads "3, 4,5" into [3, 4, 5]. One bad number makes the whole result an error.
pub fn parse_list(text: &str) -> Result<Vec<i64>, ParseIntError> {
    // The return type tells both `parse` and `collect` what to make. `collect`
    // stops at the first error.
    text.split(',').map(|part| part.trim().parse()).collect()
}

/// Separates good and bad parts, for a message like "these 2 are wrong".
/// "1,x,3" becomes ([1, 3], ["x"]). The parts are trimmed.
pub fn sort_out(text: &str) -> (Vec<i64>, Vec<&str>) {
    // Two results at once: here a plain loop is clearer than a clever chain.
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for part in text.split(',').map(str::trim) {
        match part.parse() {
            Ok(number) => good.push(number),
            Err(_) => bad.push(part),
        }
    }
    (good, bad)
}

/// Adds up the prices of the items in the basket. If one of them has no price
/// in the list, there is no total: `None`.
pub fn basket_total(prices: &HashMap<&str, u32>, basket: &[&str]) -> Option<u32> {
    // `filter_map` would skip unknown items and return a wrong total. Summing
    // up `Option`s gives `None` if one of them is `None`.
    basket.iter().map(|item| prices.get(item).copied()).sum()
}

/// Lists the names of the people in every city, in the order of the input.
/// Every element is (name, city).
pub fn people_by_city<'a>(people: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    // `collect` into a map replaces the value when a key comes again. For
    // groups we need to add to the value, and the entry API does that.
    let mut cities: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(name, city) in people {
        cities.entry(city).or_default().push(name);
    }
    cities
}
