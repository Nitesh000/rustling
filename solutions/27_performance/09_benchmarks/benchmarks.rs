// benchmarks: Is it really faster? (one possible solution)

use std::hint::black_box;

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
    for _ in 0..warmup {
        black_box(work());
    }
    (0..samples)
        .map(|_| {
            // Many rounds per sample: the clock itself takes time, and it is
            // too coarse for work of a few nanoseconds.
            let start = now();
            for _ in 0..rounds {
                black_box(work());
            }
            (now() - start) as f64 / f64::from(rounds)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub median: f64,
    pub spread: f64,
}

/// The value in the middle, or the average of the two in the middle. `None`
/// if there are no samples.
pub fn median(samples: &[f64]) -> Option<f64> {
    let mut sorted = samples.to_vec();
    // `f64` has no `Ord` because of NaN. `total_cmp` puts every value in order.
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        n if n % 2 == 1 => Some(sorted[middle]),
        _ => Some(f64::midpoint(sorted[middle - 1], sorted[middle])),
    }
}

/// Median and spread of the samples.
pub fn summarize(samples: &[f64]) -> Option<Summary> {
    let median = self::median(samples)?;
    let distances: Vec<f64> = samples.iter().map(|sample| (sample - median).abs()).collect();
    Some(Summary { median, spread: self::median(&distances)? })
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
    let difference = (old.median - new.median).abs();
    let noise = 3.0 * old.spread.max(new.spread);
    // The 1 % matters when the samples are suspiciously equal: a spread of 0
    // would turn the tiniest difference into a discovery.
    if difference <= noise || difference <= old.median * 0.01 {
        Verdict::Unclear
    } else if new.median < old.median {
        Verdict::Faster(old.median / new.median)
    } else {
        Verdict::Slower(new.median / old.median)
    }
}
