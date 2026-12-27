// parameters: Give a function what it needs
//
// A function is a named piece of work that you can use again and again:
//
//     fn add(a: i32, b: i32) -> i32 {
//         a + b
//     }
//
// `a` and `b` are its parameters. You write the type of each one, always. The
// type after `->` says what the function gives back (returns). The result is
// the last line, without a semicolon. You use the function like this:
//
//     let sum = add(2, 3);          // a is 2, b is 3
//
// Rust checks the types for you. It can't check the meaning: the first value
// goes to the first parameter, whatever the names are.
//
// YOUR TASK: repair the program, so that it prints
//
//     Hello, Ada!
//     The garden has 12 square metres.
//     A 50 euro jacket costs 40 euros after 20 percent off.
//
// Check it:  cargo run -- check parameters
// Stuck?     cargo run -- hint parameters

fn main() {
    greet("Ada");

    let garden = area(4, 3);
    println!("The garden has {garden} square metres.");

    let jacket = discounted(20, 50);
    println!("A 50 euro jacket costs {jacket} euros after 20 percent off.");
}

fn greet(name) {
    println!("Hello, {name}!");
}

fn area(width: u32, height: u32) {
    width * height
}

fn discounted(price: u32, percent: u32) -> u32 {
    price - price * percent / 100
}
