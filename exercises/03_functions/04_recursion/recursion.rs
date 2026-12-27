// recursion: A function that calls itself
//
// Some problems contain a smaller copy of themselves. Then a function may call
// itself. This one adds up all numbers from 1 to n:
//
//     fn sum_up_to(n: u32) -> u32 {
//         if n == 0 {
//             return 0;                // the base case: the end is reached
//         }
//         n + sum_up_to(n - 1)         // a smaller copy of the problem
//     }
//
// Two things must be right: there is a base case, and every call gets closer to
// it. If not, the function calls itself until the memory for calls (the "stack")
// is full, and the program dies with "stack overflow".
//
// YOUR TASK: write the three functions without loops. For each of them, think
// first: what is the smallest case, where the answer is clear?
//
// Check it:  cargo run -- check recursion
// Stuck?     cargo run -- hint recursion

/// n! ("n factorial") is 1 * 2 * 3 * ... * n, and 0! is 1.
/// `n` is at most 20. The result for 21 doesn't fit into a `u64`.
pub fn factorial(n: u64) -> u64 {
    // TODO
    todo!("the factorial of {n}")
}

/// Adds up the digits of a number: 407 gives 4 + 0 + 7 = 11.
/// `n % 10` is the last digit, and `n / 10` is the number without it.
pub fn digit_sum(n: u64) -> u64 {
    // TODO
    todo!("the sum of the digits of {n}")
}

/// The greatest number that divides both a and b. Euclid found the rule more
/// than 2000 years ago: if b is 0, the answer is a. If not, it is the same as
/// the answer for b and the rest of a / b.
pub fn greatest_common_divisor(a: u64, b: u64) -> u64 {
    // TODO
    todo!("the greatest common divisor of {a} and {b}")
}
