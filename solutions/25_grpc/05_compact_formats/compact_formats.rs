// compact_formats: How small can it get? (one possible solution)

// How many bytes are these?
pub const JSON_POINT: usize = 13; //        {"x":1,"y":2}
pub const POSTCARD_POINT: usize = 2; //     01 02
pub const SMALL_NUMBER: usize = 2; //       AC 02. The type is u64, but only the value counts
pub const BIGGEST_U32: usize = 5; //        4 x 7 = 28 bits are not enough. Bigger than the plain 4 bytes!
pub const MINUS_ONE: usize = 1; //          -1 becomes 1
pub const TEXT: usize = 7; //               the length 6, then 6 bytes
pub const LIST: usize = 4; //               the length 3, then 1 2 3
pub const ARRAY: usize = 3; //              1 2 3
pub const HALF: usize = 9; //               1 for Some, then 8 bytes. JSON needs 3 here

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Reading gives an error.
    Error,
    /// Reading works, and every field that both versions have is right.
    Right,
    /// Reading works, but at least one value is wrong.
    Wrong,
}

// We wrote `Order { id: 7_u32, count: 2_u32 }` and read the bytes with a newer
// version of the struct. What happens?

// JSON has names, so the order doesn't matter.
pub const JSON_FIELDS_SWAPPED: Outcome = Outcome::Right;
// The dangerous one: no error, but now somebody gets 7 pieces of article 2.
pub const POSTCARD_FIELDS_SWAPPED: Outcome = Outcome::Wrong;
pub const JSON_FIELD_ADDED: Outcome = Outcome::Right;
// `default` is for a missing field. postcard can't see that it is missing: it
// simply reads on and hits the end. For data that outlives a program version,
// write a version number first, or use a format with field numbers (protobuf).
pub const POSTCARD_FIELD_ADDED: Outcome = Outcome::Error;
