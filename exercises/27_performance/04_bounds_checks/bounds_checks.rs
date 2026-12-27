// bounds_checks: Loops without an index
//
// `list[i]` compares `i` with the length every time, so that a wrong index
// panics instead of reading foreign memory. One check is cheap. In a hot loop
// millions of them add up, and worse: they often stop the compiler from
// handling several numbers in one step.
//
// You don't need `unsafe` to avoid them. An iterator can't go wrong, so it
// needs no check:
//
//     for (a, b) in left.iter().zip(right) { ... }
//     for pair in list.chunks_exact(2) { ... }
//
// The compiler removes many checks by itself. So in real life: measure first.
//
// YOUR TASK: rewrite the three functions, so that they need no index on
// `Samples`. It has `iter()`, `chunks_exact()` and `len()`, like a slice.
//
// Check it:  cargo run -- check bounds_checks
// Stuck?     cargo run -- hint bounds_checks

mod samples;
pub use samples::Samples;

/// Multiplies the samples in pairs and adds everything up.
///
/// # Panics
/// If the two don't have the same length.
pub fn dot(left: &Samples, right: &Samples) -> i64 {
    assert_eq!(left.len(), right.len(), "both sides need the same length");
    let mut sum = 0;
    for i in 0..left.len() {
        sum += i64::from(left[i]) * i64::from(right[i]);
    }
    sum
}

/// The largest difference between two neighbours, or 0 if there are none.
pub fn max_jump(samples: &Samples) -> u32 {
    let mut max = 0;
    for i in 1..samples.len() {
        max = max.max(samples[i].abs_diff(samples[i - 1]));
    }
    max
}

/// Stereo sound is stored as left, right, left, right... This returns the
/// average of each pair. A single sample at the end is dropped.
pub fn stereo_to_mono(samples: &Samples) -> Vec<i32> {
    let mut mono = Vec::new();
    for i in 0..samples.len() / 2 {
        mono.push(samples[2 * i].midpoint(samples[2 * i + 1]));
    }
    mono
}
