// moves: Every value has one owner (one possible solution)

fn main() {
    let draft = String::from("Dear Ada");
    let letter = draft;
    // The text belongs to `letter` now, so we ask `letter` for it.
    println!("Written: {letter}");

    // The text moves into `sign` and comes back as its result. If nobody takes
    // the result, the text is gone.
    let letter = sign(letter);
    println!("Signed: {letter}");

    // Numbers are copied, so `pages` stays usable.
    let pages = 2;
    let stamps = pages;
    println!("Pages: {pages}, stamps: {stamps}");

    // After `post` there is no letter to ask. Take what you need before you give
    // a value away. The length is a number and doesn't depend on the text.
    let length = letter.len();
    post(letter);
    println!("The letter had {length} letters.");
}

/// Adds a name at the end, and gives the letter back.
fn sign(mut letter: String) -> String {
    letter.push_str(", yours, Sam");
    letter
}

/// Sends the letter away. Nobody gets it back. Its memory is freed at the
/// closing brace, because that is where its last owner goes away.
fn post(letter: String) {
    println!("Posted: {letter}");
}
