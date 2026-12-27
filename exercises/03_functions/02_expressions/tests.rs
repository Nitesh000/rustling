use expressions::{bigger, shipping_cost, to_fahrenheit};

#[test]
fn to_fahrenheit_converts() {
    assert_eq!(
        to_fahrenheit(0.0),
        32.0,
        "water freezes at 0 C, which is 32 F"
    );
    assert_eq!(
        to_fahrenheit(100.0),
        212.0,
        "water boils at 100 C, which is 212 F"
    );
}

#[test]
fn bigger_works_in_both_orders() {
    assert_eq!(
        bigger(9, 4),
        9,
        "bigger(9, 4): the first number is the bigger one"
    );
    assert_eq!(
        bigger(4, 9),
        9,
        "bigger(4, 9): the second number is the bigger one"
    );
    assert_eq!(
        bigger(-3, -8),
        -3,
        "bigger(-3, -8): -3 is closer to zero, so it is bigger"
    );
    assert_eq!(bigger(5, 5), 5, "bigger(5, 5): both are the same");
}

#[test]
fn shipping_depends_on_the_weight() {
    assert_eq!(shipping_cost(3, 50), 11, "3 kg: 5 + 3 * 2 euros");
    assert_eq!(shipping_cost(0, 50), 5, "0 kg: only the base price is left");
}

#[test]
fn shipping_is_free_for_big_orders() {
    assert_eq!(
        shipping_cost(3, 99),
        11,
        "99 euros are not enough for free shipping"
    );
    assert_eq!(
        shipping_cost(3, 100),
        0,
        "from 100 euros on, shipping is free"
    );
}
