use deref_coercion::{Tracked, count_words, save_if_changed};

#[test]
fn a_tracked_text_can_be_used_like_a_text() {
    let text = Tracked::new(String::from("one two three"));
    assert_eq!(text.len(), 13, "a method of String");
    assert!(text.starts_with("one"), "a method of str");
    assert_eq!(count_words(&text), 3, "&Tracked<String> becomes &String, and that becomes &str");
    assert_eq!(*text, "one two three");
}

#[test]
fn reading_is_not_a_change() {
    let mut text = Tracked::new(String::from("hello"));
    let _ = text.len();
    let _ = text.to_uppercase();
    assert!(!Tracked::is_changed(&text));
    text.push('!');
    assert!(Tracked::is_changed(&text), "`push` needs a `&mut String`, so it goes through `deref_mut`");
    assert_eq!(*text, "hello!");
}

#[test]
fn it_works_for_other_types() {
    let mut scores = Tracked::new(vec![3, 1, 2]);
    assert_eq!(scores.iter().sum::<i32>(), 6);
    assert!(!Tracked::is_changed(&scores));
    scores.sort();
    assert_eq!(scores[0], 1);
    assert!(Tracked::is_changed(&scores));

    let mut number = Tracked::new(1);
    *number += 1;
    assert_eq!(*number, 2);
    assert!(Tracked::is_changed(&number));
}

#[test]
fn a_document_is_saved_only_after_a_change() {
    let mut document = Tracked::new(String::from("Dear Ada"));
    let mut disk = Vec::new();
    assert!(!save_if_changed(&mut document, &mut disk), "nothing has changed yet");
    document.push_str(", hello");
    assert!(save_if_changed(&mut document, &mut disk));
    assert!(!save_if_changed(&mut document, &mut disk), "saving is not a change, and the document is saved now");
    document.clear();
    assert!(save_if_changed(&mut document, &mut disk));
    assert_eq!(disk, ["Dear Ada, hello", ""]);
}
