// vectors2: Changing a list while you walk through it (one possible solution)

/// Every shelf gets `extra` more items.
pub fn restock(shelves: &mut [u32], extra: u32) {
    // `copied()` made a copy of each number, and only the copy grew.
    for count in shelves {
        *count += extra;
    }
}

/// Every order with more than 100 pieces also gets a check, which is a new
/// order with 1 piece at the end of the list. The checks get no check.
pub fn add_checks(orders: &mut Vec<u32>) {
    // First look, then change. The loop is over before the list grows.
    let mut big = 0;
    for pieces in orders.iter() {
        if *pieces > 100 {
            big += 1;
        }
    }
    orders.resize(orders.len() + big, 1);
}

/// Removes all orders with 0 pieces. The others keep their order.
pub fn remove_empty(orders: &mut Vec<u32>) {
    // After `remove(i)` the next element slides to position i, and the old
    // loop jumped over it. `retain` gets this right. It is also faster,
    // because it moves every element only once.
    orders.retain(|&pieces| pieces != 0);
}
