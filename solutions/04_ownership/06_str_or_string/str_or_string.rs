// str_or_string: Two types for text (one possible solution)

fn main() {
    // `user` grows later, so it must be a `String`. `String::from("Ada")` does
    // the same as `to_string`.
    let mut user: String = "Ada".to_string();
    let file = file_name(&user, "txt");

    welcome(&user); // Rust turns `&String` into `&str` by itself
    welcome("guest");
    user.push_str(" Lovelace");
    welcome(&user);

    println!("Saved as {file}");
}

// Only reads the name, so it takes the type that accepts every text.
fn welcome(name: &str) {
    println!("Welcome, {name}!");
}

fn file_name(name: &str, ending: &str) -> String {
    // Two borrowed texts can't be added: neither of them owns memory that could
    // take the result. `format!` creates a new `String` for it.
    format!("{name}.{ending}")
}
