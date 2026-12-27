// rayon_iter: All cores, please
//
// The crate `rayon` runs iterators on all cores. Often one word is enough:
//
//     use rayon::prelude::*;
//     let total: u64 = numbers.par_iter().map(|n| n * n).sum();
//
// `collect` keeps the order, no matter which thread was faster. `reduce` joins
// partial results: it needs a start value and a way to join two of them.
//
//     .reduce(|| 0, |a, b| a + b)
//
// It is tempting to let all threads write into one `Mutex<HashMap>`. But then
// they spend their time waiting for each other. Give each part its own result
// and join the results at the end.
//
// YOUR TASK: these functions are correct, but they use one core. Make them
// parallel. `render` and `score` are expensive: call them once for each photo.
//
// Check it:  cargo run -- check rayon_iter
// Stuck?     cargo run -- hint rayon_iter

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub name: String,
    pub tags: Vec<String>,
}

/// Renders a thumbnail of every photo, in the same order.
pub fn thumbnails<T: Send>(photos: &[Photo], render: impl Fn(&Photo) -> T + Sync + Send) -> Vec<T> {
    photos.iter().map(render).collect()
}

/// The photo with the highest score. If several have it, the first of them.
pub fn best_photo(photos: &[Photo], score: impl Fn(&Photo) -> u64 + Sync + Send) -> Option<&Photo> {
    let mut best: Option<(u64, &Photo)> = None;
    for photo in photos {
        let points = score(photo);
        if best.is_none_or(|(top, _)| points > top) {
            best = Some((points, photo));
        }
    }
    best.map(|(_, photo)| photo)
}

/// How often each tag is used. `clean` brings a tag into its normal form.
pub fn tag_counts(
    photos: &[Photo],
    clean: impl Fn(&str) -> String + Sync + Send,
) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for photo in photos {
        for tag in &photo.tags {
            *counts.entry(clean(tag)).or_default() += 1;
        }
    }
    counts
}
