// rayon_iter: All cores, please (one possible solution)

use std::cmp::Reverse;
use std::collections::HashMap;

use rayon::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub name: String,
    pub tags: Vec<String>,
}

/// Renders a thumbnail of every photo, in the same order.
pub fn thumbnails<T: Send>(photos: &[Photo], render: impl Fn(&Photo) -> T + Sync + Send) -> Vec<T> {
    photos.par_iter().map(render).collect()
}

/// The photo with the highest score. If several have it, the first of them.
pub fn best_photo(photos: &[Photo], score: impl Fn(&Photo) -> u64 + Sync + Send) -> Option<&Photo> {
    photos
        .par_iter()
        .enumerate()
        // "The first" has no meaning between threads. The position is part of the
        // key, so the result doesn't depend on who was faster.
        .map(|(position, photo)| ((score(photo), Reverse(position)), photo))
        .max_by_key(|(key, _)| *key)
        .map(|(_, photo)| photo)
}

/// How often each tag is used. `clean` brings a tag into its normal form.
pub fn tag_counts(
    photos: &[Photo],
    clean: impl Fn(&str) -> String + Sync + Send,
) -> HashMap<String, usize> {
    photos
        .par_iter()
        // Every part counts into a map of its own, without any lock.
        .fold(HashMap::new, |mut counts, photo| {
            for tag in &photo.tags {
                *counts.entry(clean(tag)).or_default() += 1;
            }
            counts
        })
        // Then the maps are joined in pairs.
        .reduce(HashMap::new, |mut all, part| {
            for (tag, count) in part {
                *all.entry(tag).or_default() += count;
            }
            all
        })
}
