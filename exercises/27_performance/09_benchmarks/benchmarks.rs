// benchmarks: Is it really faster?
//
// You run a program twice and get 10.2 ms and 9.9 ms. That says nothing: other
// programs, the cache and the temperature change every result. The crate
// `criterion` takes many samples and does statistics. You build its core:
//
//   - Warm up first. The first rounds fill the caches and are always slow.
//   - `std::hint::black_box(value)` hides a value from the optimizer. Without
//     it the compiler may delete work whose result nobody uses.
//   - Compare the median, the value in the middle. One hiccup of the system
//     ruins an average, but not a median.
//   - The spread is the median distance from the median (the "MAD"). If two
//     results differ by less than the noise, you have learned nothing.
//
//     samples 10, 11, 12, 13, 99      median 12
//     distances 2, 1, 0, 1, 87        spread 1
//
// YOUR TASK: write the four functions. The clock is a parameter, so that the
// tests can use a fake one.
//
// Check it:  cargo run -- check benchmarks
// Stuck?     cargo run -- hint benchmarks

/// Runs `work` `warmup` times without measuring. Then takes `samples` samples:
/// each is the time of `rounds` calls together, divided by `rounds`.
/// `now` returns the time in nanoseconds. It may be slow, so call it only
/// before and after each sample.
pub fn measure<R>(
    mut now: impl FnMut() -> u64,
    mut work: impl FnMut() -> R,
    warmup: usize,
    samples: usize,
    rounds: u32,
) -> Vec<f64> {
    // TODO
    let _ = (now(), work());
    todo!("{warmup} times unmeasured, then {samples} samples of {rounds} rounds")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub median: f64,
    pub spread: f64,
}

/// The value in the middle, or the average of the two in the middle. `None`
/// if there are no samples.
pub fn median(samples: &[f64]) -> Option<f64> {
    // TODO
    todo!("the median of {samples:?}")
}

/// Median and spread of the samples.
pub fn summarize(samples: &[f64]) -> Option<Summary> {
    // TODO
    todo!("summarize {samples:?}")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// How many times faster: 2.0 means that it takes half the time.
    Faster(f64),
    /// How many times slower: 2.0 means that it takes twice the time.
    Slower(f64),
    Unclear,
}

/// Compares two results. The difference of the medians has to be more than 3
/// times the larger spread, and also more than 1 % of the old median.
/// Otherwise the answer is `Unclear`.
pub fn compare(old: Summary, new: Summary) -> Verdict {
    // TODO
    todo!("compare {old:?} with {new:?}")
}
