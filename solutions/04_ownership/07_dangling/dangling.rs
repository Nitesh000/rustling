// dangling: References must not outlive their value (one possible solution)

fn main() {
    let label = make_label("books", 7);
    println!("Label: {label}");

    let is_winter = false;
    // `destination` is needed after the `if`, so it must own the text. Each
    // text moves out of its block before the block ends.
    // (Changing the type to `String` and writing `destination = city;` works too.)
    let destination = if is_winter {
        String::from("Lisbon")
    } else {
        String::from("Reykjavik")
    };
    println!("Going to: {destination}");
}

// `label` is created here and would be freed at the closing brace. Returning the
// `String` itself makes the caller its new owner. The text isn't copied.
fn make_label(name: &str, number: u32) -> String {
    let label = format!("{}-{number}", name.to_uppercase());
    label
}
