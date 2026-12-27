// mutability: Values that change
//
// In Rust a variable keeps its value, unless you say that it may change. The
// word for that is `mut`, short for "mutable":
//
//     let mut lives = 3;
//     lives = 2;         // a new value, without `let`
//     lives += 1;        // short for: lives = lives + 1
//
// Why isn't everything mutable? Because whoever reads `let seats = 40;` knows
// that it is still 40 at the end of the program. That makes code easy to follow.
//
// YOUR TASK: make the program compile. Use `mut` only where a value changes.
// It should print
//
//     Leaving the station with 10 passengers.
//     At the market there are 25 passengers.
//     At the museum there are 19 passengers.
//     21 of 40 seats are free.
//
// Check it:  cargo run -- check mutability
// Stuck?     cargo run -- hint mutability

fn main() {
    let seats = 40;
    let passengers = 10;
    println!("Leaving the station with {passengers} passengers.");

    passengers += 15;
    println!("At the market there are {passengers} passengers.");

    passengers -= 6;
    println!("At the museum there are {passengers} passengers.");

    let free = seats - passengers;
    println!("{free} of {seats} seats are free.");
}
