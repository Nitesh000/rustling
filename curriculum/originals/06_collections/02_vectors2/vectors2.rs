// vectors2: Changing a list while you walk through it
//
// Three ways to walk through a `Vec`:
//
//     for n in &nums { }        // look at each element
//     for n in &mut nums { }    // change each element: *n += 1
//     for n in nums { }         // use the list up
//
// While a loop looks at a list, nobody may add or remove elements. A `Vec`
// that grows can move to a new place in memory, and the loop would read
// memory that is gone. In C++ this is a famous crash. In Rust it is a compile
// error.
//
// YOUR TASK: repair the three functions, so that they do what their comments
// say. They don't have to keep their loops.
//
// Check it:  cargo run -- check vectors2
// Stuck?     cargo run -- hint vectors2

/// Every shelf gets `extra` more items.
pub fn restock(shelves: &mut [u32], extra: u32) {
    for mut count in shelves.iter().copied() {
        count += extra;
    }
}

/// Every order with more than 100 pieces also gets a check, which is a new
/// order with 1 piece at the end of the list. The checks get no check.
pub fn add_checks(orders: &mut Vec<u32>) {
    for pieces in orders.iter() {
        if *pieces > 100 {
            orders.push(1);
        }
    }
}

/// Removes all orders with 0 pieces. The others keep their order.
pub fn remove_empty(orders: &mut Vec<u32>) {
    let mut i = 0;
    while i < orders.len() {
        if orders[i] == 0 {
            orders.remove(i);
        }
        i += 1;
    }
}
