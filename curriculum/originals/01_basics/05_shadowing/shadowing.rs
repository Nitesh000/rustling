// shadowing: Same name, new variable
//
// You may use `let` again with a name that is already taken. This creates a
// second variable that hides ("shadows") the first one. It may even have
// another type:
//
//     let stars = "*****";
//     let stars = stars.len();     // now the number 5
//
// A variable lives until the closing brace of the block it was created in.
// After that brace, the hidden variable is visible again:
//
//     let x = 1;
//     {
//         let x = 2;               // a second variable
//         println!("{x}");         // 2
//     }
//     println!("{x}");             // 1
//
// An assignment without `let` is something else: it changes the variable that
// is already there.
//
// YOUR TASK: this program compiles, but its output is wrong. In the game, slow
// motion ends together with its block, and bonus points are kept for good.
// Change only words like `let` and `mut`. It should print
//
//     Slow motion: speed 2
//     Normal speed: 8
//     Bonus round: 15 points
//     Final score: 15 points
//
// Check it:  cargo run -- check shadowing
// Stuck?     cargo run -- hint shadowing

fn main() {
    let mut speed = 8;
    let points = 10;

    {
        speed = speed / 4;
        println!("Slow motion: speed {speed}");
    }
    println!("Normal speed: {speed}");

    {
        let points = points + 5;
        println!("Bonus round: {points} points");
    }
    println!("Final score: {points} points");
}
