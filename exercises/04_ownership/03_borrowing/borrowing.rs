// borrowing: Look at it, but don't take it
//
// Often a function only wants to look at a value. Then it shouldn't become the
// owner. It borrows the value instead, with a reference, written `&`:
//
//     fn print_twice(text: &String) {        // borrows a String
//         println!("{text} {text}");
//     }
//
//     let word = String::from("tea");
//     print_twice(&word);                    // lend it
//     println!("{word}");                    // still ours
//
// The `&` is needed in both places: in the type, and where you call the
// function. When the function ends, only the reference goes away. The text stays
// with its owner. You can lend a value as often as you like.
//
// YOUR TASK: change the functions and the calls, so that `main` keeps its diary.
// Don't use `.clone()`. It should print
//
//     Words: 8
//     The letter e: 4 times
//     The diary is longer than the note: true
//     Diary: Rain in the morning, sun in the evening
//     Note: Buy milk
//
// Check it:  cargo run -- check borrowing
// Stuck?     cargo run -- hint borrowing

fn main() {
    let diary = String::from("Rain in the morning, sun in the evening");
    let note = String::from("Buy milk");

    let words = count_words(diary);
    println!("Words: {words}");

    let times = count_letter(diary, 'e');
    println!("The letter e: {times} times");

    let longer = is_longer(diary, note);
    println!("The diary is longer than the note: {longer}");

    println!("Diary: {diary}");
    println!("Note: {note}");
}

fn count_words(text: String) -> usize {
    text.split_whitespace().count()
}

fn count_letter(text: String, wanted: char) -> usize {
    let mut count = 0;
    for letter in text.chars() {
        if letter == wanted {
            count += 1;
        }
    }
    count
}

fn is_longer(first: String, second: String) -> bool {
    first.len() > second.len()
}
