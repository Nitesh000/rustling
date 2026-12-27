// loop_labels: Loops inside loops
//
// `break` leaves a loop, and `continue` jumps to its next round. With a loop
// inside a loop, both mean the inner one. To reach the outer loop, give it a
// name that starts with a single quote:
//
//     'days: for day in 1..=7 {
//         for hour in 0..24 {
//             if day == 3 && hour == 12 {
//                 break 'days;          // leaves both loops
//             }
//         }
//     }
//
// YOUR TASK: the program compiles, but it prints too much. It should find only
// the first solution, and only the prime numbers (the numbers that no smaller
// number except 1 divides):
//
//     3 * 8 = 24
//     Prime: 2
//     Prime: 3
//     Prime: 5
//     Prime: 7
//     Prime: 11
//
// Check it:  cargo run -- check loop_labels
// Stuck?     cargo run -- hint loop_labels

fn main() {
    // Which two numbers from 1 to 9 give 24?
    for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 24 {
                println!("{a} * {b} = 24");
                break;
            }
        }
    }

    for number in 2..=12 {
        for divisor in 2..number {
            // `%` is the rest of a division. No rest: `divisor` divides `number`.
            if number % divisor == 0 {
                continue;
            }
        }
        println!("Prime: {number}");
    }
}
