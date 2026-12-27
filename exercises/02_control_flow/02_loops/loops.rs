// loops: Again and again
//
// Rust has three loops:
//
//     while fuel > 0 { fuel -= 1; }        as long as the condition is true
//     for price in [5, 8] { ... }          once for every value in a list
//     loop { ... }                         forever, until a `break`
//
// `[5, 8]` is an array: a list with a fixed length. And `loop` can give you a
// result. It is the value after `break`:
//
//     let mut n = 1;
//     let first_above_50 = loop {
//         n *= 3;
//         if n > 50 { break n; }
//     };                                   // 81
//
// (A program that never ends? Ctrl+C stops it.)
//
// YOUR TASK: write the three loops. The program should print
//
//     3...
//     2...
//     1...
//     Lift-off! The clock shows 0.
//     All parcels together weigh 15 kg.
//     After 10 hours, more than 1000 people know the secret.
//
// Check it:  cargo run -- check loops
// Stuck?     cargo run -- hint loops

fn main() {
    // TODO 1: repeat these two lines while `seconds` is greater than 0.
    let mut seconds = 3;
    println!("{seconds}...");
    seconds -= 1;
    println!("Lift-off! The clock shows {seconds}.");

    // TODO 2: use `for` to add up all the parcels, however many there are.
    let parcels = [4, 9, 2];
    let mut weight = 0;
    weight += parcels[0];
    println!("All parcels together weigh {weight} kg.");

    // TODO 3: one person knows a secret, and every hour the number of people who
    // know it doubles. Use `loop` to find out after how many hours it is more
    // than 1000 people.
    let hours = 0;
    println!("After {hours} hours, more than 1000 people know the secret.");
}
