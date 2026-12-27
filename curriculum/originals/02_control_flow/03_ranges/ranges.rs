// ranges: From here to there
//
// A range is a row of numbers, and `for` can walk through it:
//
//     1..4                   1 2 3           the end is not included
//     1..=4                  1 2 3 4         the end is included
//     (1..4).rev()           3 2 1           reversed
//     (0..10).step_by(5)     0 5             in steps
//
// A range always counts up. If its start is bigger than its end, it is empty.
// That is not an error: the loop just doesn't run at all.
//
// YOUR TASK: this program compiles, but every line of its output is wrong. Find
// out why. It should print
//
//     1 + 2 + ... + 10 = 55
//     Floors: 5 4 3 2 1
//     Bus at minute: 0 15 30 45 60
//
// Check it:  cargo run -- check ranges
// Stuck?     cargo run -- hint ranges

fn main() {
    let mut sum = 0;
    for n in 1..10 {
        sum += n;
    }
    println!("1 + 2 + ... + 10 = {sum}");

    // `print!` works like `println!`, but stays on the same line.
    print!("Floors:");
    for floor in 5..1 {
        print!(" {floor}");
    }
    println!();

    print!("Bus at minute:");
    for minute in (0..60).step_by(15) {
        print!(" {minute}");
    }
    println!();
}
