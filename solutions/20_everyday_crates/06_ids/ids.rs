// ids: Which UUID? (one possible solution)

use uuid::Uuid;

/// The namespace for `import_id`. Every project makes its own, once.
pub const IMPORTS: Uuid = Uuid::from_u128(0x6f1d_3c52_0b7e_4c0a_9d53_2a41_7be8_90c4);

/// The primary key of a new order. The table has millions of rows, and people
/// often ask for the newest ones.
pub fn new_order_id() -> Uuid {
    Uuid::now_v7()
}

/// A public link to a private photo. Nobody may learn anything from it, not
/// even when it was made.
pub fn new_share_id() -> Uuid {
    Uuid::new_v4()
}

/// The id of a customer from another system. If the import runs twice, the
/// second run must find the same ids. Two systems may use the same number for
/// different customers.
pub fn import_id(system: &str, number: &str) -> Uuid {
    // Each system gets a namespace of its own. So there is no text to join,
    // and no separator that could also be part of a name.
    let namespace = Uuid::new_v5(&IMPORTS, system.as_bytes());
    Uuid::new_v5(&namespace, number.as_bytes())
}

/// When was this id made, in milliseconds since 1970? `None` if the id doesn't
/// contain the time.
pub fn created_at_millis(id: Uuid) -> Option<u64> {
    let (seconds, nanos) = id.get_timestamp()?.to_unix();
    Some(seconds * 1000 + u64::from(nanos) / 1_000_000)
}
