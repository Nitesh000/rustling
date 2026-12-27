use unicode_text::{capitalize, is_valid_name, preview};

#[test]
fn names_are_counted_in_characters() {
    assert!(is_valid_name("Bob"));
    assert!(!is_valid_name("Al"));
    assert!(is_valid_name("abcdefghij"));
    assert!(!is_valid_name("abcdefghijk"));
    assert!(is_valid_name("Анастасия"), "9 characters are allowed, even if they take 18 bytes");
    assert!(!is_valid_name("李"), "1 character is too short, even if it takes 3 bytes");
}

#[test]
fn preview_in_english() {
    assert_eq!(preview("Hello world", 5), "Hello…");
    assert_eq!(preview("Hello", 5), "Hello", "nothing was cut off, so there is no …");
    assert_eq!(preview("", 5), "");
    assert_eq!(preview("Hello", 0), "…");
}

#[test]
fn preview_cuts_between_characters() {
    assert_eq!(preview("crème brûlée", 3), "crè…");
    assert_eq!(preview("日本語のテキスト", 3), "日本語…");
    assert_eq!(preview("🦀🦀🦀", 2), "🦀🦀…");
}

#[test]
fn preview_leaves_short_texts_alone() {
    assert_eq!(preview("日本語", 3), "日本語", "3 characters fit into 3, whatever number of bytes they take");
    assert_eq!(preview("日本語", 5), "日本語");
}

#[test]
fn capitalizes_in_many_languages() {
    assert_eq!(capitalize("hello world"), "Hello world");
    assert_eq!(capitalize("émile"), "Émile");
    assert_eq!(capitalize("жук"), "Жук");
    assert_eq!(capitalize("日本"), "日本", "Japanese has no big letters, so nothing changes");
}

#[test]
fn capitalizes_strange_cases() {
    assert_eq!(capitalize(""), "");
    assert_eq!(capitalize("x"), "X");
    assert_eq!(capitalize("ßa"), "SSa", "some letters become two when they get big");
}
