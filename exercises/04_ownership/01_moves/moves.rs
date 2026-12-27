// moves: Every value has one owner
//
// `String::from("...")` creates a text that you own and that can grow. It needs
// memory, and somebody has to free that memory exactly once. Rust's answer: every
// value has one owner. When the owner goes away, the memory is freed.
//
// So this doesn't copy the text. The text moves, and has a new owner:
//
//     let a = String::from("tea");
//     let b = a;            // b owns the text now, a is no longer usable
//
// Passing a value to a function moves it too. The function can give it back
// with its result. Small, simple values like numbers, `bool` and `char` are
// different: they are just copied, and both variables stay usable.
//
// YOUR TASK: follow the letter from owner to owner. Then repair `main` without
// copying the text: no `.clone()`. It should print
//
//     Written: Dear Ada
//     Signed: Dear Ada, yours, Sam
//     Pages: 2, stamps: 2
//     Posted: Dear Ada, yours, Sam
//     The letter had 20 letters.
//
// (More about an error message: `rustc --explain E0382`.)
//
// Check it:  cargo run -- check moves
// Stuck?     cargo run -- hint moves

fn main() {
    let draft = String::from("Dear Ada");
    let letter = draft;
    println!("Written: {draft}");

    sign(letter);
    println!("Signed: {letter}");

    let pages = 2;
    let stamps = pages;
    println!("Pages: {pages}, stamps: {stamps}");

    post(letter);
    let length = letter.len();
    println!("The letter had {length} letters.");
}

/// Adds a name at the end, and gives the letter back.
fn sign(mut letter: String) -> String {
    letter.push_str(", yours, Sam");
    letter
}

/// Sends the letter away. Nobody gets it back.
fn post(letter: String) {
    println!("Posted: {letter}");
}
