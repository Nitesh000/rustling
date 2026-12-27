// compact_formats: How small can it get?
//
// JSON is easy to read, but it repeats every field name in every message.
// `postcard` is a format for Rust programs, small devices, files and caches.
// It writes only the values, one after the other. Its main rules:
//
//   - u8, i8 and bool: 1 byte. f64: always 8 bytes.
//   - bigger integers: 7 bits per byte. 0 to 127 need 1 byte, up to 16383 need 2.
//   - signed integers first become 0, -1, 1, -2, 2 ... => 0, 1, 2, 3, 4 ...
//   - String and Vec: the length, then the content. An array like [u32; 3] has
//     no length, because both sides know it.
//   - Option: 1 byte for None. For Some, 1 byte and the value.
//   - structs: the fields in order. No names, no numbers, no marks between them.
//
// The last rule has a price. When the struct changes, nothing in the old bytes
// tells that they are old.
//
// YOUR TASK: predict first, then check. tests.rs has the code that is run.
//
// Check it:  cargo run -- check compact_formats
// Stuck?     cargo run -- hint compact_formats

// How many bytes are these?
pub const JSON_POINT: usize = 0; //         Point { x: 1, y: 2 } as JSON, without spaces
pub const POSTCARD_POINT: usize = 0; //     the same as postcard, x and y are u32
pub const SMALL_NUMBER: usize = 0; //       300_u64
pub const BIGGEST_U32: usize = 0; //        u32::MAX (32 bits in groups of 7)
pub const MINUS_ONE: usize = 0; //          -1_i64
pub const TEXT: usize = 0; //               "héllo" (é is 2 bytes in UTF-8)
pub const LIST: usize = 0; //               vec![1_u32, 2, 3]
pub const ARRAY: usize = 0; //              [1_u32, 2, 3]
pub const HALF: usize = 0; //               Some(0.5_f64)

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
pub const JSON_FIELDS_SWAPPED: Outcome = Outcome::Error; //      { count, id } from JSON
pub const POSTCARD_FIELDS_SWAPPED: Outcome = Outcome::Error; //  { count, id } from postcard
pub const JSON_FIELD_ADDED: Outcome = Outcome::Error; //         { id, count, #[serde(default)] note: String }
pub const POSTCARD_FIELD_ADDED: Outcome = Outcome::Right; //     the same from postcard
