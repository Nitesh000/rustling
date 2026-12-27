// str_or_string: Two types for text
//
//     String    you own the text. It can grow, and you can give it away.
//     &str      you borrow a text that is somewhere else. You can only read it.
//
// A text in quotes, like "tea", is a `&str`: it is part of your program file.
// From one to the other:
//
//     let owned: String = "tea".to_string();    // makes a copy that you own
//     let view: &str = &owned;                  // costs nothing
//
// The second line is why `&str` is the best type for a parameter that is only
// read. It accepts a `&String` as well as a text in quotes. A parameter of the
// type `&String` accepts only the first of them.
//
// New text is a new value, so somebody must own it: a function that builds text
// returns a `String`. `format!` works like `println!`, but gives you a `String`.
//
// YOUR TASK: repair the program. Leave the three lines that call `welcome` as
// they are. It should print
//
//     Welcome, Ada!
//     Welcome, guest!
//     Welcome, Ada Lovelace!
//     Saved as Ada.txt
//
// Check it:  cargo run -- check str_or_string
// Stuck?     cargo run -- hint str_or_string

fn main() {
    let mut user: String = "Ada";
    let file = file_name(&user, "txt");

    welcome(&user);
    welcome("guest");
    user.push_str(" Lovelace");
    welcome(&user);

    println!("Saved as {file}");
}

fn welcome(name: &String) {
    println!("Welcome, {name}!");
}

fn file_name(name: &str, ending: &str) -> String {
    name + "." + ending
}
