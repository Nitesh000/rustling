use vectors2::{add_checks, remove_empty, restock};

#[test]
fn restock_changes_the_real_shelves() {
    let mut shelves = [0, 5, 12];
    restock(&mut shelves, 10);
    assert_eq!(shelves, [10, 15, 22]);
}

#[test]
fn big_orders_get_a_check() {
    let mut orders = vec![500, 20, 101];
    add_checks(&mut orders);
    assert_eq!(orders, [500, 20, 101, 1, 1], "two orders have more than 100 pieces");
}

#[test]
fn small_orders_get_no_check() {
    let mut orders = vec![100, 1];
    add_checks(&mut orders);
    assert_eq!(orders, [100, 1], "100 is not more than 100");

    let mut none = vec![];
    add_checks(&mut none);
    assert!(none.is_empty());
}

#[test]
fn empty_orders_disappear() {
    let mut orders = vec![3, 0, 7, 0];
    remove_empty(&mut orders);
    assert_eq!(orders, [3, 7]);
}

#[test]
fn neighbours_disappear_too() {
    let mut orders = vec![0, 0, 0, 4, 0, 0, 9];
    remove_empty(&mut orders);
    assert_eq!(orders, [4, 9], "[0, 0, 0, 4, 0, 0, 9] has several zeros next to each other");
}
