// adapters: The order of the steps (one possible solution)

pub struct Order {
    pub id: u32,
    pub paid: bool,
}

/// The ids of the first `n` paid orders.
pub fn first_paid(orders: &[Order], n: usize) -> Vec<u32> {
    // `take` before `filter` means: look at n orders, and keep the paid ones.
    orders.iter().filter(|order| order.paid).take(n).map(|order| order.id).collect()
}

/// All lines that contain "ERROR", with their line number in the log. Line
/// numbers start at 1.
pub fn error_lines(log: &str) -> Vec<(usize, &str)> {
    // Number the lines while all of them are still there, then filter.
    // `(1..).zip(...)` is `enumerate`, but it starts at 1.
    (1..).zip(log.lines()).filter(|(_, line)| line.contains("ERROR")).collect()
}

/// Removes the comment at the top of a file: all lines at the start that begin
/// with '#'. Lines with '#' further down belong to the text and stay.
pub fn without_header(text: &str) -> Vec<&str> {
    // `filter` asks every line. `skip_while` stops asking after the first "no".
    text.lines().skip_while(|line| line.starts_with('#')).collect()
}

/// Gives every guest a seat, in order. Guests who come after the last seat is
/// taken get `None`. Seats that are left over are not in the plan.
pub fn seat_plan<'a>(guests: &[&'a str], seats: &[u32]) -> Vec<(&'a str, Option<u32>)> {
    // `zip` ends with the shorter side, without a word. An endless row of
    // `None` behind the seats makes sure that this is always the guests.
    let seats = seats.iter().copied().map(Some).chain(std::iter::repeat(None));
    guests.iter().copied().zip(seats).collect()
}
