use sorting::{Player, rank, sort_times, unique_tags};

fn player(name: &str, score: u32) -> Player {
    Player { name: name.to_string(), score }
}

fn names(players: &[Player]) -> Vec<&str> {
    players.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn the_best_player_comes_first() {
    let mut p = [player("Ada", 10), player("Bo", 100), player("Chen", 9)];
    rank(&mut p);
    assert_eq!(names(&p), ["Bo", "Ada", "Chen"], "100, then 10, then 9 points");
}

#[test]
fn names_decide_a_draw() {
    let mut p = [player("Dina", 50), player("Ada", 50), player("Chen", 70), player("Bo", 50)];
    rank(&mut p);
    assert_eq!(names(&p), ["Chen", "Ada", "Bo", "Dina"], "with 50 points each, the names go from A to Z");
}

#[test]
fn times_from_fast_to_slow() {
    let mut t = [10.5, 9.58, 100.0, 9.6];
    sort_times(&mut t);
    assert_eq!(t, [9.58, 9.6, 10.5, 100.0]);
}

#[test]
fn a_broken_sensor_does_not_stop_the_race() {
    let mut t = [f64::NAN, 12.0, 11.0];
    sort_times(&mut t);
    assert_eq!(t[..2], [11.0, 12.0], "the real times come first, but got {t:?}");
    assert!(t[2].is_nan(), "NaN goes to the end, but got {t:?}");
}

#[test]
fn every_tag_once() {
    assert_eq!(unique_tags(&["web", "rust", "web", "cli", "rust"]), ["cli", "rust", "web"]);
    assert_eq!(unique_tags(&["rust", "rust"]), ["rust"]);
    assert!(unique_tags(&[]).is_empty());
}
