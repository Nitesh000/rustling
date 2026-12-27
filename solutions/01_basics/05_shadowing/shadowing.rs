// shadowing: Same name, new variable (one possible solution)

fn main() {
    let speed = 8;
    let mut points = 10;

    {
        // A second variable that disappears at the closing brace. The outer
        // `speed` is only hidden for a while.
        let speed = speed / 4;
        println!("Slow motion: speed {speed}");
    }
    println!("Normal speed: {speed}");

    {
        // No `let`: this changes the outer variable, so the points are kept.
        points += 5;
        println!("Bonus round: {points} points");
    }
    println!("Final score: {points} points");
}
