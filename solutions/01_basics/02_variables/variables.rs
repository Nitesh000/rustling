// variables: Giving values a name (one possible solution)

fn main() {
    let city = "Lisbon"; // a new variable starts with `let`
    let degrees = 24; // Rust sees that 24 is a whole number, so no type is needed
    let wind = 12;

    println!("Weather in {city}");
    println!("Temperature: {degrees} degrees");
    println!("Wind: {wind} km/h"); // without the braces it is just the word "wind"
}
