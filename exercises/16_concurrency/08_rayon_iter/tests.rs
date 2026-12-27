use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use rayon_iter::{Photo, best_photo, tag_counts, thumbnails};

fn photo(name: &str, tags: &[&str]) -> Photo {
    Photo { name: name.to_string(), tags: tags.iter().map(|t| t.to_string()).collect() }
}

fn album(size: usize) -> Vec<Photo> {
    (0..size).map(|i| photo(&format!("{i}"), &[if i % 3 == 0 { "Sea" } else { "sun" }])).collect()
}

fn number(photo: &Photo) -> u64 {
    photo.name.parse().unwrap()
}

/// Two calls wait here for each other. Returns false when nobody else came,
/// because the calls ran one after the other.
#[derive(Default)]
struct Meeting {
    waiting: Mutex<usize>,
    changed: Condvar,
}

impl Meeting {
    fn join(&self) -> bool {
        let mut waiting = self.waiting.lock().unwrap();
        *waiting += 1;
        self.changed.notify_all();
        let limit = Duration::from_secs(2);
        let (_guard, wait) = self.changed.wait_timeout_while(waiting, limit, |n| *n < 2).unwrap();
        !wait.timed_out()
    }
}

/// Uses four threads on every machine, even on one with a single core.
fn on_four_threads<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap().install(work)
}

#[test]
fn thumbnails_keep_their_order() {
    let photos = album(1000);
    let result = on_four_threads(|| thumbnails(&photos, number));
    assert_eq!(result, (0..1000).collect::<Vec<_>>());
}

#[test]
fn thumbnails_are_rendered_in_parallel() {
    let (photos, meeting) = (album(2), Meeting::default());
    let met = on_four_threads(|| thumbnails(&photos, |_| meeting.join()));
    assert_eq!(met, [true, true], "`thumbnails` renders one photo after the other");
}

#[test]
fn finds_the_best_photo() {
    let photos = album(1000);
    let best = on_four_threads(|| best_photo(&photos, |p| number(p) * 7 % 1000));
    assert_eq!(best, Some(&photos[857]));
    assert_eq!(best_photo(&[], number), None);
}

#[test]
fn the_first_of_the_best_wins() {
    let photos = album(1000);
    for _ in 0..20 {
        let best = on_four_threads(|| best_photo(&photos, |p| number(p) % 10));
        assert_eq!(best, Some(&photos[9]), "9, 19, 29 ... all have the highest score, 9 is first");
    }
}

#[test]
fn every_photo_is_scored_once() {
    let (photos, calls) = (album(100), AtomicUsize::new(0));
    on_four_threads(|| {
        best_photo(&photos, |p| {
            calls.fetch_add(1, Ordering::Relaxed);
            number(p)
        })
    });
    assert_eq!(calls.into_inner(), 100, "scoring is expensive, once per photo is enough");
}

#[test]
fn photos_are_scored_in_parallel() {
    let (photos, meeting) = (album(2), Meeting::default());
    // A photo that waited in vain scores 100, and that would be the first one.
    let score = |p: &Photo| if meeting.join() { number(p) } else { 100 };
    let best = on_four_threads(|| best_photo(&photos, score));
    assert_eq!(best, Some(&photos[1]), "`best_photo` scores one photo after the other");
}

#[test]
fn counts_tags() {
    let photos = album(999);
    let counts = on_four_threads(|| tag_counts(&photos, str::to_lowercase));
    assert_eq!(counts, HashMap::from([("sea".to_string(), 333), ("sun".to_string(), 666)]));
    assert_eq!(tag_counts(&[], str::to_lowercase), HashMap::new());
}

#[test]
fn a_photo_can_have_many_tags_or_none() {
    let photos = [photo("a", &["x", "Y", "y"]), photo("b", &[]), photo("c", &["X"])];
    let counts = on_four_threads(|| tag_counts(&photos, str::to_lowercase));
    assert_eq!(counts, HashMap::from([("x".to_string(), 2), ("y".to_string(), 2)]));
}

#[test]
fn tags_are_counted_in_parallel() {
    let (photos, meeting) = (album(2), Meeting::default());
    let counts = on_four_threads(|| tag_counts(&photos, |_| meeting.join().to_string()));
    let expected = HashMap::from([("true".to_string(), 2)]);
    assert_eq!(counts, expected, "`tag_counts` cleans one tag after the other");
}
