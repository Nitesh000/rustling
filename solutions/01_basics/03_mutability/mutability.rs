// mutability: Values that change (one possible solution)

fn main() {
    // `seats` and `free` never change, so they stay without `mut`. If you add it
    // anyway, the compiler warns: "variable does not need to be mutable".
    let seats = 40;
    let mut passengers = 10;
    println!("Leaving the station with {passengers} passengers.");

    passengers += 15;
    println!("At the market there are {passengers} passengers.");

    passengers -= 6;
    println!("At the museum there are {passengers} passengers.");

    let free = seats - passengers;
    println!("{free} of {seats} seats are free.");
}
