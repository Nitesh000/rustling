// sorting: Who is on top? (one possible solution)

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub name: String,
    pub score: u32,
}

/// The best player first. Players with the same score are sorted by name, or
/// they would change places on the screen each time.
pub fn rank(players: &mut [Player]) {
    // `b` before `a` turns the order of the scores around, but not the names.
    // Sorting upwards and calling `reverse()` would turn both.
    players.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));
}

/// The fastest time first. A sensor that failed reports NaN.
pub fn sort_times(times: &mut [f64]) {
    // `partial_cmp(...).unwrap()` is seen a lot, and crashes at the first NaN.
    times.sort_by(|a, b| a.total_cmp(b));
}

/// All different tags, sorted, each of them once.
///
/// `tags.dedup()` removes an element that is equal to the one before it.
pub fn unique_tags(tags: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = tags.iter().map(|t| t.to_string()).collect();
    // `dedup` compares only neighbours, so equal tags have to be neighbours
    // first. A BTreeSet would do both jobs as well.
    out.sort();
    out.dedup();
    out
}
