use clones::{badge_and_list_entry, before_and_after, shout};

/// A text with room for more, so that adding to it doesn't need new memory.
fn roomy(text: &str) -> String {
    let mut roomy = String::with_capacity(100);
    roomy.push_str(text);
    roomy
}

#[test]
fn shout_adds_one_mark() {
    assert_eq!(shout(String::from("Watch out")), "Watch out!");
    assert_eq!(shout(String::new()), "!");
}

#[test]
fn shout_copies_nothing() {
    let text = roomy("Watch out");
    let address = text.as_ptr(); // where the text is in memory
    let loud = shout(text);
    assert_eq!(
        loud.as_ptr(),
        address,
        "the result is a copy in new memory. `shout` owns `text`, so it can change `text` itself"
    );
}

#[test]
fn badge_and_list_entry_are_both_the_name() {
    let (badge, entry) = badge_and_list_entry(String::from("Mina"));
    assert_eq!(badge, "Mina", "the badge");
    assert_eq!(entry, "Mina", "the entry in the list");
}

#[test]
fn badge_and_list_entry_need_one_copy() {
    let name = roomy("Mina");
    let address = name.as_ptr();
    let (badge, entry) = badge_and_list_entry(name);
    assert!(
        badge.as_ptr() == address || entry.as_ptr() == address,
        "both results are copies, and the first text was thrown away. Two owners need two texts, \
         and you already have one of them"
    );
}

#[test]
fn before_and_after_are_different() {
    let (before, after) = before_and_after(String::from("Hello"));
    assert_eq!(before, "Hello", "the first text must stay as it was");
    assert_eq!(after, "Hello (edited)", "the second text is the edited one");
}

#[test]
fn before_and_after_need_one_copy() {
    let text = roomy("Hello");
    let address = text.as_ptr();
    let (before, after) = before_and_after(text);
    assert!(
        before.as_ptr() == address || after.as_ptr() == address,
        "one copy is enough here: the other result can be the text you were given"
    );
}
