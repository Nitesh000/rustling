// bounds_checks: Loops without an index (one possible solution)

mod samples;
pub use samples::Samples;

/// Multiplies the samples in pairs and adds everything up.
///
/// # Panics
/// If the two don't have the same length.
pub fn dot(left: &Samples, right: &Samples) -> i64 {
    // Still needed: `zip` silently stops at the end of the shorter side.
    assert_eq!(left.len(), right.len(), "both sides need the same length");
    left.iter().zip(right.iter()).map(|(&l, &r)| i64::from(l) * i64::from(r)).sum()
}

/// The largest difference between two neighbours, or 0 if there are none.
pub fn max_jump(samples: &Samples) -> u32 {
    // The list next to itself, moved by one.
    let next = samples.iter().skip(1);
    samples.iter().zip(next).map(|(a, &b)| a.abs_diff(b)).max().unwrap_or(0)
}

/// Stereo sound is stored as left, right, left, right... This returns the
/// average of each pair. A single sample at the end is dropped.
pub fn stereo_to_mono(samples: &Samples) -> Vec<i32> {
    // The pattern `&[l, r]` replaces two index operations by one length check,
    // and the compiler knows that `chunks_exact(2)` always passes it.
    samples
        .chunks_exact(2)
        .map(|pair| match *pair {
            [l, r] => l.midpoint(r),
            _ => unreachable!("chunks_exact(2) only returns pairs"),
        })
        .collect()
}
