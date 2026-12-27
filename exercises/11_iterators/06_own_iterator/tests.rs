use own_iterator::{Backoff, Playlist};

fn delays(first: u64, max: u64, retries: u32) -> Vec<u64> {
    Backoff::new(first, max, retries).collect()
}

#[test]
fn delays_double_up_to_the_maximum() {
    assert_eq!(delays(100, 1000, 6), [100, 200, 400, 800, 1000, 1000]);
}

#[test]
fn there_are_exactly_as_many_delays_as_retries() {
    assert_eq!(delays(100, 1000, 1), [100]);
    assert_eq!(delays(100, 1000, 0), [], "no retries, no waiting");
}

#[test]
fn the_first_delay_respects_the_maximum_too() {
    assert_eq!(delays(5000, 1000, 2), [1000, 1000]);
}

#[test]
fn doubling_never_overflows() {
    assert_eq!(delays(u64::MAX / 2 + 1, u64::MAX, 3), [u64::MAX / 2 + 1, u64::MAX, u64::MAX]);
}

#[test]
fn a_finished_backoff_stays_finished() {
    let mut backoff = Backoff::new(1, 10, 1);
    assert_eq!(backoff.next(), Some(1));
    assert_eq!(backoff.next(), None);
    assert_eq!(backoff.next(), None);
}

#[test]
fn the_free_methods_work() {
    let total: u64 = Backoff::new(100, 1000, 4).sum();
    assert_eq!(total, 1500);
    assert_eq!(Backoff::new(1, 100, 10).position(|delay| delay > 5), Some(3));
}

fn playlist() -> Playlist {
    Playlist::new(vec!["Yellow".to_string(), "Hey Jude".to_string()])
}

#[test]
fn looping_over_a_reference_keeps_the_playlist() {
    let playlist = playlist();
    let mut letters = 0;
    for song in &playlist {
        let song: &String = song;
        letters += song.len();
    }
    assert_eq!(letters, 14);
    assert_eq!(playlist.len(), 2, "the playlist can still be used");
}

#[test]
fn looping_over_the_playlist_gives_the_songs_away() {
    let mut mine: Vec<String> = Vec::new();
    for song in playlist() {
        mine.push(song);
    }
    assert_eq!(mine, ["Yellow", "Hey Jude"]);
}
