// collecting: One method, many results
//
// `collect` builds what the type asks for:
//
//     let list: Vec<i32> = iter.collect();
//     let map: HashMap<&str, i32> = pairs.collect();
//     let text: String = chars.collect();
//
// The most useful trick: if the elements are `Result`s, you can collect into
// ONE `Result`. It is `Ok` with everything, or the first error:
//
//     let all: Result<Vec<i32>, _> = words.map(|w| w.parse()).collect();
//
// The same works for `Option`, and also for `sum`.
//
// YOUR TASK: write the four functions.
//
// Check it:  cargo run -- check collecting
// Stuck?     cargo run -- hint collecting

use std::collections::{BTreeMap, HashMap};
use std::num::ParseIntError;

/// Reads "3, 4,5" into [3, 4, 5]. One bad number makes the whole result an error.
pub fn parse_list(text: &str) -> Result<Vec<i64>, ParseIntError> {
    todo!("parse {text:?}")
}

/// Separates good and bad parts, for a message like "these 2 are wrong".
/// "1,x,3" becomes ([1, 3], ["x"]). The parts are trimmed.
pub fn sort_out(text: &str) -> (Vec<i64>, Vec<&str>) {
    todo!("sort out {text:?}")
}

/// Adds up the prices of the items in the basket. If one of them has no price
/// in the list, there is no total: `None`.
pub fn basket_total(prices: &HashMap<&str, u32>, basket: &[&str]) -> Option<u32> {
    todo!("look up {basket:?} in {prices:?}")
}

/// Lists the names of the people in every city, in the order of the input.
/// Every element is (name, city).
pub fn people_by_city<'a>(people: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    // TODO: collecting pairs into a map keeps only the last name of a city.
    people.iter().map(|&(name, city)| (city, vec![name])).collect()
}
