use struct_lifetimes::Match;

/// Callers write small helpers like this one. The Match is gone at the end of
/// the function, and only the text stays.
fn value_of(line: &str) -> Option<&str> {
    let found = Match::find(line, "=")?;
    Some(found.after())
}

fn key_of(line: &str) -> Option<&str> {
    let found = Match::find(line, "=")?;
    Some(found.before())
}

#[test]
fn before_and_after() {
    let m = Match::find("a big house", "big").expect("the word is there");
    assert_eq!(m.before(), "a ");
    assert_eq!(m.after(), " house");
    assert_eq!(m.marked(), "a *big* house");
}

#[test]
fn at_the_edges() {
    let m = Match::find("big", "big").expect("the word is there");
    assert_eq!((m.before(), m.after()), ("", ""));
    assert!(Match::find("a small house", "big").is_none());
}

#[test]
fn results_live_as_long_as_the_text() {
    let line = String::from("color=blue");
    assert_eq!(key_of(&line), Some("color"));
    assert_eq!(value_of(&line), Some("blue"));
    assert_eq!(value_of("no equals sign"), None);
}

#[test]
fn the_search_word_may_disappear() {
    let text = String::from("a big house");
    let found = {
        let word = String::from("big");
        Match::find(&text, &word)
    };
    assert_eq!(found.expect("the word is there").marked(), "a *big* house");
}
