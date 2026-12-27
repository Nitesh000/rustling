// dangling: References must not outlive their value
//
// A value is freed when its owner goes away. A reference that is still around
// would then point to memory that is no longer ours. In C and C++ such a
// "dangling" reference is a famous source of crashes and security holes. Rust
// doesn't compile it:
//
//     let r;
//     {
//         let word = String::from("tea");
//         r = &word;
//     }                      // word is freed here...
//     println!("{r}");       // ...so what should this print?
//
// Rust says "`word` does not live long enough". You can't fix that with a
// different reference. Ask instead: who should own the value, so that it lives
// long enough? Often the answer is to give the value away instead of lending it.
//
// YOUR TASK: repair the program without `.clone()`. It should print
//
//     Label: BOOKS-7
//     Going to: Reykjavik
//
// Check it:  cargo run -- check dangling
// Stuck?     cargo run -- hint dangling

fn main() {
    let label = make_label("books", 7);
    println!("Label: {label}");

    let is_winter = false;
    let destination: &String;
    if is_winter {
        let city = String::from("Lisbon");
        destination = &city;
    } else {
        let city = String::from("Reykjavik");
        destination = &city;
    }
    println!("Going to: {destination}");
}

fn make_label(name: &str, number: u32) -> &str {
    let label = format!("{}-{number}", name.to_uppercase());
    &label
}
