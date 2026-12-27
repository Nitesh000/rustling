// variables: Giving values a name
//
// `let` creates a variable: a name for a value. Inside the text of `println!`,
// a name in curly braces is replaced by its value:
//
//     let apples = 3;
//     println!("I have {apples} apples.");    // I have 3 apples.
//
// Rust never guesses a value for you. A variable must get one before you use it.
//
// YOUR TASK: repair the program, so that it prints
//
//     Weather in Lisbon
//     Temperature: 24 degrees
//     Wind: 12 km/h
//
// Check it:  cargo run -- check variables
// Stuck?     cargo run -- hint variables

fn main() {
    city = "Lisbon";
    let degrees: i32;
    let wind = 12;

    println!("Weather in {city}");
    println!("Temperature: {degrees} degrees");
    println!("Wind: wind km/h");
}
