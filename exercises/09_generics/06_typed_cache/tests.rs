use typed_cache::{Cache, Source};

/// Knows the squares of 0 to 99, and writes down every question.
#[derive(Default)]
struct Squares {
    asked: Vec<u32>,
}

impl Source for Squares {
    type Key = u32;
    type Value = u32;

    fn load(&mut self, key: &u32) -> Option<u32> {
        self.asked.push(*key);
        if *key < 100 { Some(key * key) } else { None }
    }
}

/// The value has no traits at all, and the key can't be copied.
struct Page {
    html: String,
}

struct Pages;

impl Source for Pages {
    type Key = String;
    type Value = Page;

    fn load(&mut self, key: &String) -> Option<Page> {
        Some(Page { html: format!("<h1>{key}</h1>") })
    }
}

fn squares<const SIZE: usize>() -> Cache<Squares, SIZE> {
    Cache::new(Squares::default())
}

#[test]
fn the_second_question_is_answered_from_memory() {
    let mut cache = squares::<4>();
    assert_eq!(cache.get(&3), Some(&9));
    assert_eq!(cache.get(&3), Some(&9));
    assert_eq!(cache.into_source().asked, [3], "the source must be asked only once");
}

#[test]
fn it_never_holds_more_than_its_size() {
    let mut cache = squares::<3>();
    for key in 0..50 {
        assert_eq!(cache.get(&key), Some(&(key * key)));
        assert!(cache.len() <= 3, "room for 3, but there are {} entries", cache.len());
    }
    assert_eq!(cache.len(), 3);
}

#[test]
fn a_full_cache_forgets_the_least_recently_used() {
    let mut cache = squares::<2>();
    cache.get(&1);
    cache.get(&2);
    cache.get(&1); // now 2 has waited longer than 1
    cache.get(&3); // so 2 has to go
    cache.get(&1);
    assert_eq!(cache.into_source().asked, [1, 2, 3], "1 was used last, so it must still be there. A hit counts as a use");
}

#[test]
fn the_forgotten_entry_is_loaded_again() {
    let mut cache = squares::<2>();
    for key in [1, 2, 3, 1] {
        cache.get(&key);
    }
    assert_eq!(cache.into_source().asked, [1, 2, 3, 1]);
}

#[test]
fn a_missing_value_is_not_stored_and_costs_nobody_the_place() {
    let mut cache = squares::<2>();
    cache.get(&1);
    cache.get(&2);
    assert_eq!(cache.get(&500), None);
    assert_eq!(cache.get(&500), None);
    assert_eq!(cache.len(), 2, "nothing may be thrown away for a value that doesn't exist");
    cache.get(&1);
    cache.get(&2);
    assert_eq!(cache.into_source().asked, [1, 2, 500, 500]);
}

#[test]
fn forget_makes_the_source_answer_again() {
    let mut cache = squares::<2>();
    cache.get(&5);
    assert!(cache.forget(&5));
    assert!(!cache.forget(&5), "it is already gone");
    assert!(cache.is_empty());
    cache.get(&5);
    assert_eq!(cache.into_source().asked, [5, 5]);
}

#[test]
fn the_hit_rate_counts_every_get() {
    let mut cache = squares::<4>();
    assert_eq!(cache.hit_rate(), 0.0, "0 divided by 0 is NaN, and nobody wants that in a dashboard");
    cache.get(&1);
    cache.get(&1);
    cache.get(&1);
    cache.get(&500);
    assert_eq!(cache.hit_rate(), 0.5, "2 hits and 2 misses");
}

#[test]
fn keys_and_values_can_be_any_type() {
    let mut cache: Cache<Pages, 1> = Cache::new(Pages);
    let html = |page: Option<&Page>| page.map(|p| p.html.clone());
    assert_eq!(html(cache.get(&"home".to_string())).as_deref(), Some("<h1>home</h1>"));
    assert_eq!(html(cache.get(&"about".to_string())).as_deref(), Some("<h1>about</h1>"));
    assert_eq!(cache.len(), 1);
}
