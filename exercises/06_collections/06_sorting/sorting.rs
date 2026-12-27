// sorting: Who is on top?
//
// `sort` uses the natural order: small to large. For everything else you say
// what to compare:
//
//     words.sort_by_key(|w| w.len());               // short words first
//     words.sort_by_key(|w| Reverse(w.len()));      // long words first
//     nums.sort_by(|a, b| b.cmp(a));                // large to small
//     people.sort_by(|a, b| a.city.cmp(&b.city).then(a.age.cmp(&b.age)));
//
// `then` decides when the first comparison is a draw. Floating point numbers
// have no `cmp`, because of the special value NaN ("not a number"). Use
// `a.total_cmp(&b)` for them, which has a place for NaN too: after all others.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check sorting
// Stuck?     cargo run -- hint sorting

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub name: String,
    pub score: u32,
}

/// The best player first. Players with the same score are sorted by name, or
/// they would change places on the screen each time.
pub fn rank(players: &mut [Player]) {
    // TODO
    todo!("sort {players:?}")
}

/// The fastest time first. A sensor that failed reports NaN.
pub fn sort_times(times: &mut [f64]) {
    // TODO
    todo!("sort {times:?}")
}

/// All different tags, sorted, each of them once.
///
/// `tags.dedup()` removes an element that is equal to the one before it.
pub fn unique_tags(tags: &[&str]) -> Vec<String> {
    // TODO
    todo!("find the different tags in {tags:?}")
}
