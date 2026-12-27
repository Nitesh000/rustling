// recursion: A function that calls itself (one possible solution)

/// n! ("n factorial") is 1 * 2 * 3 * ... * n, and 0! is 1.
/// `n` is at most 20. The result for 21 doesn't fit into a `u64`.
pub fn factorial(n: u64) -> u64 {
    // With `n == 1` as the base case, factorial(0) would miss it and go on to
    // 0 - 1, which crashes for a `u64`.
    if n == 0 {
        return 1;
    }
    n * factorial(n - 1)
}

/// Adds up the digits of a number: 407 gives 4 + 0 + 7 = 11.
/// `n % 10` is the last digit, and `n / 10` is the number without it.
pub fn digit_sum(n: u64) -> u64 {
    // Test n, not the last digit. The last digit of 100 is 0 as well, but there
    // is more to add.
    if n == 0 {
        return 0;
    }
    n % 10 + digit_sum(n / 10)
}

/// The greatest number that divides both a and b. Euclid found the rule more
/// than 2000 years ago: if b is 0, the answer is a. If not, it is the same as
/// the answer for b and the rest of a / b.
pub fn greatest_common_divisor(a: u64, b: u64) -> u64 {
    // The rest is always smaller than b, so the base case is sure to come.
    if b == 0 {
        a
    } else {
        greatest_common_divisor(b, a % b)
    }
}
