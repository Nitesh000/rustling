use closures::{affordable, make_discount, nearest_first};

#[test]
fn a_discount_remembers_its_percentage() {
    let sale = make_discount(20);
    let staff = make_discount(50);
    assert_eq!(sale(1000), 800);
    assert_eq!(staff(1000), 500, "every closure has its own `percent`");
    assert_eq!(sale(500), 400, "a closure can be called many times");
    assert_eq!(make_discount(0)(999), 999);
}

#[test]
fn affordable_includes_the_budget_itself() {
    assert_eq!(affordable(vec![500, 100, 501, 300], 500), [500, 100, 300]);
    assert_eq!(affordable(vec![500], 0), []);
}

#[test]
fn the_nearest_price_comes_first() {
    let mut prices = [100, 900, 480, 530];
    nearest_first(&mut prices, 500);
    assert_eq!(prices, [480, 530, 100, 900], "100 and 900 are both 400 away, so they keep their order");
}

#[test]
fn prices_below_the_target_are_no_problem() {
    let mut prices = [0, 3, 10];
    nearest_first(&mut prices, 4);
    assert_eq!(prices, [3, 0, 10], "0 - 4 is not possible with u32, but the distance is 4");
}
