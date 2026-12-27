use longest::{find_line, longest, shortest_word};

#[test]
fn the_longer_text() {
    let a = String::from("short");
    let b = String::from("much longer");
    assert_eq!(longest(&a, &b), "much longer");
    assert_eq!(longest(&b, &a), "much longer");
    assert_eq!(longest("one", "two"), "one", "the first one wins if both are equally long");
}

#[test]
fn a_line_borrows_only_from_the_text() {
    let text = String::from("name: Ada\ncity: Lagos\n");
    let line;
    {
        // This prefix is gone after the block. The line has to stay usable,
        // because it is a part of `text`.
        let prefix = format!("{}:", "city");
        line = find_line(&text, &prefix);
    }
    assert_eq!(line, Some("city: Lagos"));
    assert_eq!(find_line(&text, "age"), None);
}

#[test]
fn a_word_does_not_need_the_list() {
    let text = String::from("some words are longer");
    let word;
    {
        // The list is gone after the block, but the words are parts of `text`.
        let list: Vec<&str> = text.split(' ').collect();
        word = shortest_word(&list, "nothing");
    }
    assert_eq!(word, "are");
    assert_eq!(shortest_word(&[], "nothing"), "nothing");
}
