// adapters: The order of the steps
//
// Iterator adapters are small steps that you connect to a chain:
//
//     (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).take(2)    // 4, 16
//
// Every step only sees what the step before it lets through. So the order
// matters, and so does the choice between adapters that look alike. A wrong
// chain compiles, and with small test data it often gives the right answer.
//
// YOUR TASK: every function here has one mistake. Compare what the comment
// says with what the chain does, and repair it.
//
// Check it:  cargo run -- check adapters
// Stuck?     cargo run -- hint adapters

pub struct Order {
    pub id: u32,
    pub paid: bool,
}

/// The ids of the first `n` paid orders.
pub fn first_paid(orders: &[Order], n: usize) -> Vec<u32> {
    orders.iter().take(n).filter(|order| order.paid).map(|order| order.id).collect()
}

/// All lines that contain "ERROR", with their line number in the log. Line
/// numbers start at 1.
pub fn error_lines(log: &str) -> Vec<(usize, &str)> {
    log.lines()
        .filter(|line| line.contains("ERROR"))
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .collect()
}

/// Removes the comment at the top of a file: all lines at the start that begin
/// with '#'. Lines with '#' further down belong to the text and stay.
pub fn without_header(text: &str) -> Vec<&str> {
    text.lines().filter(|line| !line.starts_with('#')).collect()
}

/// Gives every guest a seat, in order. Guests who come after the last seat is
/// taken get `None`. Seats that are left over are not in the plan.
pub fn seat_plan<'a>(guests: &[&'a str], seats: &[u32]) -> Vec<(&'a str, Option<u32>)> {
    guests.iter().zip(seats).map(|(guest, seat)| (*guest, Some(*seat))).collect()
}
