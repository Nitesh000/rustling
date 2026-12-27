// basic_types: Numbers, letters, yes and no (one possible solution)

fn main() {
    let size: char = 'M'; // double quotes would make it text, a `&str`
    let open: bool = true; // a number is never a yes or a no in Rust
    println!("Size: {size}, open: {open}");

    let price: f64 = 2.5;
    let cups: i32 = 3;
    let total: f64 = price * f64::from(cups);
    println!("{cups} cups cost {total}");

    let guests: i32 = 2;
    // Convert first, then divide. `f64::from(cups / guests)` divides whole
    // numbers, and the half cup is already lost when the conversion happens.
    let cups_per_guest: f64 = f64::from(cups) / f64::from(guests);
    println!("Cups per guest: {cups_per_guest}");
}
