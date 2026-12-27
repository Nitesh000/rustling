// fizzbuzz_plus: FizzBuzz with a twist
//
// FizzBuzz is a counting game, and a famous question in job interviews. Instead
// of a number that 3 divides, you say "Fizz". If 5 divides it, you say "Buzz".
// If both do, you say "FizzBuzz".
//
// Our version has a third word, "Bazz" for 7. Now a number can need any mix of
// three words. Writing an `if` for every mix is a lot of work, and a fourth word
// would double it. Is there a way that needs only one `if` per word?
//
// These two help:
//
//     n % 3 == 0          true if 3 divides n
//     print!("Fizz");     prints without starting a new line
//
// YOUR TASK: a small project. Print one line for every number from 85 to 105.
// Numbers without a word are printed as they are. At the end, say how many of
// those there were. The output starts and ends like this:
//
//     Buzz
//     86
//     Fizz
//     ...
//     104
//     FizzBuzzBazz
//     Plain numbers: 9
//
// Check it:  cargo run -- check fizzbuzz_plus
// Stuck?     cargo run -- hint fizzbuzz_plus

fn main() {
    let plain_numbers = 0;

    for n in 85..=105 {
        // TODO: words instead of some numbers
        println!("{n}");
    }

    println!("Plain numbers: {plain_numbers}");
}
