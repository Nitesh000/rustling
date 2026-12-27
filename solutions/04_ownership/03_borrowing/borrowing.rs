// borrowing: Look at it, but don't take it (one possible solution)

fn main() {
    let diary = String::from("Rain in the morning, sun in the evening");
    let note = String::from("Buy milk");

    let words = count_words(&diary);
    println!("Words: {words}");

    let times = count_letter(&diary, 'e');
    println!("The letter e: {times} times");

    let longer = is_longer(&diary, &note);
    println!("The diary is longer than the note: {longer}");

    // `main` never stopped being the owner, so it can still print both.
    println!("Diary: {diary}");
    println!("Note: {note}");
}

// The functions only read, so they only borrow. Their bodies don't change.
fn count_words(text: &String) -> usize {
    text.split_whitespace().count()
}

// `wanted` stays as it is: a `char` is copied anyway.
fn count_letter(text: &String, wanted: char) -> usize {
    let mut count = 0;
    for letter in text.chars() {
        if letter == wanted {
            count += 1;
        }
    }
    count
}

// In real code you would write `&str` here. The exercise `str_or_string` in this
// chapter shows why.
fn is_longer(first: &String, second: &String) -> bool {
    first.len() > second.len()
}
