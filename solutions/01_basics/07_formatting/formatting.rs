// formatting: Print a receipt (one possible solution)

fn main() {
    let number = 42;
    let coffee = 2.5;
    let sandwich = 12.0;
    let water = 0.95;
    let note = "no sugar";
    // Calculated, not typed in: it stays right when a price changes.
    let total = coffee + sandwich + water;

    println!("Receipt no. {number:04}");
    // An empty name before the colon means "the next value after the text".
    println!("{:<12}{coffee:>7.2}", "Coffee");
    println!("{:<12}{sandwich:>7.2}", "Sandwich");
    println!("{:<12}{water:>7.2}", "Water");
    println!("-------------------");
    println!("{:<12}{total:>7.2}", "Total");
    println!("Note: {note:?}"); // `?` adds the quotes
}
