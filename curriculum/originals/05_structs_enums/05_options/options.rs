// options: Maybe a seat
//
// Rust has no `null`. A value that may be missing has the type `Option<T>`:
//
//     enum Option<T> { None, Some(T) }
//
//     let seat: Option<usize> = Some(3);
//     match seat {
//         Some(n) => println!("seat {n}"),
//         None => println!("no seat"),
//     }
//     seat.unwrap_or(0)       // 3, and 0 if it is None
//     seat.map(|n| n + 1)     // Some(4), and None stays None
//
// `|n| n + 1` is a closure: a small function without a name.
//
// `seat.unwrap()` takes the value out and crashes on `None`. It is tempting,
// and it is the reason for many crashes in real programs.
//
// YOUR TASK: write the three functions without `unwrap`.
//
// Check it:  cargo run -- check options
// Stuck?     cargo run -- hint options

/// Index of the first free seat. `true` means that a seat is taken.
pub fn first_free(taken: &[bool]) -> Option<usize> {
    // TODO
    todo!("search in {taken:?}")
}

/// "seat 1" for the first free seat, or "sold out". People count seats from 1.
pub fn seat_label(taken: &[bool]) -> String {
    // TODO: use first_free
    todo!("make a label for {taken:?}")
}

/// The first letter of the middle name. Many people have no middle name, and
/// some web forms send an empty text.
pub fn middle_initial(middle_name: Option<&str>) -> Option<char> {
    // TODO: `text.chars().next()` is the first letter of a text, as an Option.
    todo!("find the first letter of {middle_name:?}")
}
