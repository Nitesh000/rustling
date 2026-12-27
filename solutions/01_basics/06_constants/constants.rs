// constants: Numbers with a meaning (one possible solution)

// All of them stand together at the top, where a reader looks for them.
const SECONDS_PER_MINUTE: u32 = 60;
const MINUTES_PER_HOUR: u32 = 60;
const HOURS_PER_DAY: u32 = 24;
const SECONDS_PER_HOUR: u32 = SECONDS_PER_MINUTE * MINUTES_PER_HOUR;
const SECONDS_PER_DAY: u32 = SECONDS_PER_HOUR * HOURS_PER_DAY;

fn main() {
    println!("An hour has {SECONDS_PER_HOUR} seconds.");
    println!("A day has {SECONDS_PER_DAY} seconds.");

    // This one belongs to a single film, so it is a variable, not a constant.
    let film_hours = 2;
    let film_seconds = film_hours * SECONDS_PER_HOUR;
    println!("A film of {film_hours} hours has {film_seconds} seconds.");
}
