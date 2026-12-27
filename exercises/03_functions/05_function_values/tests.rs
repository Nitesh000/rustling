use function_values::{discount_for, full_price, half_price, repeated, ten_euros_off, total};

fn plus_one(cents: u32) -> u32 {
    cents + 1
}

#[test]
fn half_price_halves() {
    assert_eq!(half_price(5000), 2500, "half_price(5000)");
    assert_eq!(half_price(99), 49, "half_price(99) drops the half cent");
}

#[test]
fn ten_euros_off_stops_at_zero() {
    assert_eq!(ten_euros_off(2500), 1500, "ten_euros_off(2500)");
    assert_eq!(ten_euros_off(1000), 0, "ten_euros_off(1000)");
    assert_eq!(
        ten_euros_off(999),
        0,
        "ten_euros_off(999): we don't pay customers to take things"
    );
}

#[test]
fn discount_for_finds_the_function() {
    assert_eq!(
        discount_for("HALF")(3000),
        1500,
        "the code HALF on 30 euros"
    );
    assert_eq!(discount_for("TEN")(3000), 2000, "the code TEN on 30 euros");
    assert_eq!(
        discount_for("full moon")(3000),
        3000,
        "an unknown code gives no discount"
    );
}

#[test]
fn total_discounts_every_price() {
    assert_eq!(total([1000, 2000, 500], full_price), 3500, "no discount");
    assert_eq!(total([1000, 2000, 500], half_price), 1750, "half price");
    assert_eq!(
        total([1500, 2000, 500], ten_euros_off),
        1500,
        "the discount is for each price (500 + 1000 + 0), not for the sum"
    );
}

#[test]
fn total_works_with_any_function() {
    assert_eq!(
        total([1, 2, 3], plus_one),
        9,
        "`total` must use the function it is given"
    );
}

#[test]
fn repeated_builds_on_the_result_before() {
    assert_eq!(
        repeated(half_price, 3, 8000),
        1000,
        "8000, 4000, 2000, 1000"
    );
    assert_eq!(repeated(ten_euros_off, 2, 2500), 500, "2500, 1500, 500");
    assert_eq!(
        repeated(half_price, 0, 8000),
        8000,
        "0 times changes nothing"
    );
}
