// basic_types: Numbers, letters, yes and no
//
// Every value has a type. These are the ones you meet first:
//
//     i32     whole number, may be negative     -7
//     u32     whole number, never negative      7
//     f64     number with a decimal point       2.5
//     bool    yes or no                         true, false
//     char    one character, single quotes      'x'
//     &str    text, double quotes               "hello"
//
// Rust never converts one type into another silently, not even a whole number
// into one with a decimal point. You do it yourself: `f64::from(7)` is 7.0.
//
// Dividing two whole numbers gives a whole number: 7 / 2 is 3, and the rest is
// thrown away. But 7.0 / 2.0 is 3.5.
//
// YOUR TASK: repair the program. Leave the types after the colons as they are.
// It should print
//
//     Size: M, open: true
//     3 cups cost 7.5
//     Cups per guest: 1.5
//
// Check it:  cargo run -- check basic_types
// Stuck?     cargo run -- hint basic_types

fn main() {
    let size: char = "M";
    let open: bool = 1;
    println!("Size: {size}, open: {open}");

    let price: f64 = 2.5;
    let cups: i32 = 3;
    let total: f64 = price * cups;
    println!("{cups} cups cost {total}");

    let guests: i32 = 2;
    let cups_per_guest: f64 = f64::from(cups / guests);
    println!("Cups per guest: {cups_per_guest}");
}
