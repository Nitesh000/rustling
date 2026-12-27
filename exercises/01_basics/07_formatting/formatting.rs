// formatting: Print a receipt
//
// After a colon inside the braces you say how a value should look:
//
//     let n = 7;
//     let pi = 3.14159;
//     let word = "tea";
//
//     {n:03}        007          at least 3 digits, filled with zeros
//     {pi:.2}       3.14         2 digits after the point
//     {word:<6}|    tea   |      6 wide, on the left
//     {word:>6}|       tea|      6 wide, on the right
//     {pi:>6.2}|      3.14|      6 wide, on the right, 2 digits after the point
//     {word:?}      "tea"        the way a programmer wants to see it
//
// YOUR TASK: a small project to finish the chapter. The program compiles, but
// nobody wants a receipt that looks like this. Names are 12 wide, and prices are
// 7 wide with 2 digits after the point. It should print exactly
//
//     Receipt no. 0042
//     Coffee         2.50
//     Sandwich      12.00
//     Water          0.95
//     -------------------
//     Total         15.45
//     Note: "no sugar"
//
// Check it:  cargo run -- check formatting
// Stuck?     cargo run -- hint formatting

fn main() {
    let number = 42;
    let coffee = 2.5;
    let sandwich = 12.0;
    let water = 0.95;
    let note = "no sugar";

    println!("Receipt no. {number}");
    println!("{}{coffee}", "Coffee");
    println!("{}{sandwich}", "Sandwich");
    println!("{}{water}", "Water");
    println!("-------------------");
    // TODO: the line with the total
    println!("Note: {note}");
}
