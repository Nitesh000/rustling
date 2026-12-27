use feature_flags::*;
use std::sync::Arc;

fn user(id: &str) -> User<'_> {
    User { id, country: "DE" }
}

fn on(flags: &Flags, name: &str) -> Vec<String> {
    (0..1000)
        .map(|n| format!("user{n}"))
        .filter(|id| flags.is_enabled(name, &user(id)))
        .collect()
}

fn rollout(percent: u8) -> Flags {
    Flags::parse(&format!(
        "[a]\nenabled = true\nrollout = {percent}\n[b]\nenabled = true\nrollout = {percent}"
    ))
    .unwrap()
}

#[test]
fn broken_files_are_refused() {
    let bad = |text: &str| Flags::parse(text).expect_err(&format!("this must be refused: {text}"));
    assert!(
        bad("[shop]\nenabled = true\nrollout = 101").contains("shop"),
        "say which flag is wrong"
    );
    bad("[shop]\nenabeld = true\nenabled = false");
    bad("[shop]\nrollout = 10");
    bad("[shop");
    assert!(
        Flags::parse("[shop]\nenabled = true").is_ok(),
        "everything else has a default"
    );
    assert_eq!(Flags::parse(""), Ok(Flags::default()), "no flags is fine");
}

#[test]
fn the_bucket_follows_the_recipe() {
    assert_eq!(bucket("new_checkout", "anna"), 53);
    assert_eq!(bucket("new_checkout", "ben"), 79);
    assert_eq!(bucket("dark_mode", "anna"), 94);
}

#[test]
fn unknown_flags_and_new_flags_are_off() {
    let flags = Flags::parse("[fresh]\nenabled = true").unwrap();
    assert!(!flags.is_enabled("no_such_flag", &user("anna")));
    assert!(on(&flags, "fresh").is_empty(), "the default rollout is 0 %");
}

#[test]
fn the_rollout_reaches_the_right_share() {
    assert_eq!(on(&rollout(0), "a").len(), 0, "0 % is nobody");
    assert_eq!(on(&rollout(100), "a").len(), 1000, "100 % is everybody");
    let quarter = on(&rollout(25), "a").len();
    assert!(
        (200..=300).contains(&quarter),
        "25 % of 1000 users should be about 250, not {quarter}"
    );
}

#[test]
fn a_bigger_rollout_only_adds_users() {
    let (small, big) = (on(&rollout(10), "a"), on(&rollout(50), "a"));
    let lost: Vec<_> = small.iter().filter(|id| !big.contains(id)).collect();
    assert!(
        lost.is_empty(),
        "these users had the feature and lost it: {lost:?}"
    );
}

#[test]
fn different_flags_reach_different_users() {
    let flags = rollout(20);
    let b = on(&flags, "b");
    let both = on(&flags, "a").iter().filter(|id| b.contains(id)).count();
    assert!(
        both < 100,
        "{both} users got both features. By chance it would be about 40 of 1000"
    );
}

#[test]
fn countries_and_the_allow_list() {
    let flags = Flags::parse(
        "[f]\nenabled = true\nrollout = 100\ncountries = [\"DE\", \"FR\"]\nallow = [\"anna\"]",
    )
    .unwrap();
    let is_on = |id, country| flags.is_enabled("f", &User { id, country });
    assert!(is_on("ben", "DE") && is_on("ben", "FR"));
    assert!(
        !is_on("ben", "US"),
        "the rollout is only for some countries"
    );
    assert!(is_on("anna", "US"), "the allow list works in every country");
}

#[test]
fn the_kill_switch_wins() {
    let flags = Flags::parse("[f]\nenabled = false\nrollout = 100\nallow = [\"anna\"]").unwrap();
    assert!(on(&flags, "f").is_empty());
    assert!(
        !flags.is_enabled("f", &user("anna")),
        "off means off, also for the allow list"
    );
}

#[test]
fn reload_swaps_everything_or_nothing() {
    let store = FlagStore::default();
    assert!(
        !store.snapshot().is_enabled("f", &user("anna")),
        "a new store has no flags"
    );
    store.reload("[f]\nenabled = true\nrollout = 100").unwrap();
    let during_a_request = store.snapshot();
    assert!(store.reload("[f]\nenabled = true\nrollout = 200").is_err());
    assert!(
        store.snapshot().is_enabled("f", &user("anna")),
        "after a broken file the old flags stay"
    );
    store.reload("[g]\nenabled = true").unwrap();
    assert!(
        !store.snapshot().is_enabled("f", &user("anna")),
        "f is not in the new file"
    );
    assert!(
        during_a_request.is_enabled("f", &user("anna")),
        "a running request keeps its snapshot"
    );
}

#[test]
fn many_threads_share_one_store() {
    let store = Arc::new(FlagStore::default());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| (0..200).for_each(|_| drop(store.snapshot())));
        }
        s.spawn(|| {
            (0..50).for_each(|_| {
                store
                    .reload("[f]\nenabled = true\nallow = [\"anna\"]")
                    .unwrap()
            })
        });
    });
    assert!(store.snapshot().is_enabled("f", &user("anna")));
}
