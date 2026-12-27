// if_expressions: Decisions
//
// `if` runs a block only when its condition is true. The condition must be a
// `bool`. Rust doesn't treat numbers as yes or no, as some languages do:
//
//     if age >= 18 { println!("Welcome!"); }
//
// In Rust an `if` also has a value: the last line of the block that ran,
// written without a semicolon. So you can store it in a variable:
//
//     let price = if age < 12 { 0 } else { 15 };
//
// Both blocks must give the same type, because `price` can only have one.
//
// YOUR TASK: repair the program, so that it prints
//
//     You have 3 new messages.
//     Battery: low
//     Minutes left: 30
//
// Check it:  cargo run -- check if_expressions
// Stuck?     cargo run -- hint if_expressions

fn main() {
    let messages = 3;
    if messages {
        println!("You have {messages} new messages.");
    }

    let battery = 15;
    let status = if battery < 20 {
        "low";
    } else {
        "good";
    };
    println!("Battery: {status}");

    let minutes_left = if battery > 0 { battery * 2 } else { "none" };
    println!("Minutes left: {minutes_left}");
}
