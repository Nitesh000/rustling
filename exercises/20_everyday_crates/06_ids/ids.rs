// ids: Which UUID?
//
// A UUID is a number with 128 bits that you can make anywhere, without asking
// a central database. There are several versions, each for another job:
//
//     v4   random. Tells nothing and can't be guessed.
//     v5   computed from a namespace and a name. The same input always gives
//          the same id.
//     v7   starts with the time in milliseconds. New ids sort behind old ones,
//          which keeps the index of a database fast.
//
//     Uuid::new_v4();  Uuid::new_v5(&namespace, b"name");  Uuid::now_v7();
//
// YOUR TASK: choose the right version for each function and write it.
//
// Check it:  cargo run -- check ids
// Stuck?     cargo run -- hint ids

use uuid::Uuid;

/// The namespace for `import_id`. Every project makes its own, once.
pub const IMPORTS: Uuid = Uuid::from_u128(0x6f1d_3c52_0b7e_4c0a_9d53_2a41_7be8_90c4);

/// The primary key of a new order. The table has millions of rows, and people
/// often ask for the newest ones.
pub fn new_order_id() -> Uuid {
    todo!("an id that sorts by time")
}

/// A public link to a private photo. Nobody may learn anything from it, not
/// even when it was made.
pub fn new_share_id() -> Uuid {
    todo!("an id that tells nothing")
}

/// The id of a customer from another system. If the import runs twice, the
/// second run must find the same ids. Two systems may use the same number for
/// different customers.
pub fn import_id(system: &str, number: &str) -> Uuid {
    todo!("an id made from {system:?} and {number:?}")
}

/// When was this id made, in milliseconds since 1970? `None` if the id doesn't
/// contain the time.
pub fn created_at_millis(id: Uuid) -> Option<u64> {
    todo!("read the time from {id}")
}
