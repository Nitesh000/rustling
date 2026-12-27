use recursion::{digit_sum, factorial, greatest_common_divisor};

#[test]
fn factorial_multiplies() {
    assert_eq!(factorial(1), 1, "factorial(1)");
    assert_eq!(factorial(5), 120, "factorial(5) is 1 * 2 * 3 * 4 * 5");
    assert_eq!(factorial(20), 2_432_902_008_176_640_000, "factorial(20)");
}

#[test]
fn factorial_of_zero_is_one() {
    assert_eq!(
        factorial(0),
        1,
        "factorial(0) is 1. If it were 0, every bigger one would be 0 too"
    );
}

#[test]
fn digit_sum_adds_the_digits() {
    assert_eq!(digit_sum(407), 11, "digit_sum(407) is 4 + 0 + 7");
    assert_eq!(digit_sum(7), 7, "digit_sum(7): there is only one digit");
    assert_eq!(
        digit_sum(100),
        1,
        "digit_sum(100): zeros at the end don't stop the count"
    );
    assert_eq!(digit_sum(0), 0, "digit_sum(0)");
    assert_eq!(digit_sum(u64::MAX), 87, "digit_sum of the biggest u64");
}

#[test]
fn greatest_common_divisor_follows_euclid() {
    assert_eq!(greatest_common_divisor(12, 18), 6, "6 divides 12 and 18");
    assert_eq!(
        greatest_common_divisor(18, 12),
        6,
        "the order doesn't matter"
    );
    assert_eq!(
        greatest_common_divisor(9, 28),
        1,
        "only 1 divides both 9 and 28"
    );
    assert_eq!(
        greatest_common_divisor(5, 0),
        5,
        "if b is 0, the answer is a"
    );
    assert_eq!(
        greatest_common_divisor(0, 5),
        5,
        "greatest_common_divisor(0, 5)"
    );
}

#[test]
fn greatest_common_divisor_is_quick() {
    let (a, b) = (1_000_000_007, 2);
    assert_eq!(
        greatest_common_divisor(a, b),
        1,
        "Euclid's rule needs only 3 calls here"
    );
}
