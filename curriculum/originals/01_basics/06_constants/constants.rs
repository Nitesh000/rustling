// constants: Numbers with a meaning
//
// What does `86400` mean in the middle of a program? A constant gives such a
// number a name, and one single place where you can change it:
//
//     const MAX_PLAYERS: u32 = 4;
//     const MAX_CARDS: u32 = MAX_PLAYERS * 10;
//
// The differences from `let`:
//   - The type is required.
//   - The name is written in CAPITAL_LETTERS by convention.
//   - It can stand outside of functions, and the whole file can use it.
//   - Its value is calculated while your program is compiled. So it can use
//     other constants, but no variables: those exist only while it runs.
//
// YOUR TASK: repair the constants. The program should print
//
//     An hour has 3600 seconds.
//     A day has 86400 seconds.
//     A film of 2 hours has 7200 seconds.
//
// Check it:  cargo run -- check constants
// Stuck?     cargo run -- hint constants

const SECONDS_PER_MINUTE = 60;

fn main() {
    let minutes_per_hour: u32 = 60;
    const SECONDS_PER_HOUR: u32 = SECONDS_PER_MINUTE * minutes_per_hour;
    const SECONDS_PER_DAY: u32 = SECONDS_PER_HOUR * 24;

    println!("An hour has {SECONDS_PER_HOUR} seconds.");
    println!("A day has {SECONDS_PER_DAY} seconds.");

    let film_hours = 2;
    let film_seconds = film_hours * SECONDS_PER_HOUR;
    println!("A film of {film_hours} hours has {film_seconds} seconds.");
}
