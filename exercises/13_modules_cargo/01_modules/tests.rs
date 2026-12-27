use modules::menu::{COFFEE, PIZZA, SOUP};
use modules::order::Order;
use modules::order::discount;

#[test]
fn a_small_order_costs_the_sum_of_its_dishes() {
    let order = Order { dishes: vec![SOUP, COFFEE] };
    assert_eq!(order.subtotal(), 950);
    assert_eq!(order.total(), 950, "no discount below 30.00");
}

#[test]
fn a_big_order_gets_ten_percent_off() {
    let order = Order { dishes: vec![PIZZA, PIZZA, COFFEE, COFFEE] };
    assert_eq!(order.subtotal(), 3000);
    assert_eq!(order.total(), 2700, "the discount starts at exactly 30.00");
}

#[test]
fn the_discount_can_be_shown_on_its_own() {
    let order = Order { dishes: vec![PIZZA, PIZZA, PIZZA] };
    assert_eq!(discount::for_order(&order), 360);
}
