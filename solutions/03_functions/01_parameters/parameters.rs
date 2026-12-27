// parameters: Give a function what it needs (one possible solution)

fn main() {
    greet("Ada");

    let garden = area(4, 3);
    println!("The garden has {garden} square metres.");

    // Two parameters of the same type are easy to mix up, and the compiler can't
    // notice. Look at the signature when you call such a function.
    let jacket = discounted(50, 20);
    println!("A 50 euro jacket costs {jacket} euros after 20 percent off.");
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

// Without `-> u32` the function promises to return nothing.
fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn discounted(price: u32, percent: u32) -> u32 {
    price - price * percent / 100
}
