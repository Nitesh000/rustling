// simd_search: Many bytes in one step
//
// A processor register holds 8 bytes, or 16 to 64 with SIMD instructions. Fast
// search tools compare a whole register at once instead of single bytes. The
// trick works with a normal `u64` too. This is 0 if no byte of `v` is 0:
//
//     (v - 0x0101010101010101) & !v & 0x8080808080808080
//
// (The subtraction may go below zero, and that is fine: `wrapping_sub`.)
// Otherwise the lowest bit that is set belongs to the first byte that is 0.
// And `v XOR needle needle needle...` is 0 exactly where the needle is.
//
// For real work use the crate `memchr`. `memchr::memmem` finds texts,
// `memchr::memchr` and `memchr::memrchr` find the next and the last byte.
//
// YOUR TASK:
//   1. `find_byte` has to look at 8 bytes per step.
//   2. `grep` should jump from match to match with memchr. Don't walk through
//      the lines without a match one by one.
//
// Check it:  cargo run -- check simd_search
// Stuck?     cargo run -- hint simd_search

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

/// The position of the first `needle` within 8 bytes.
pub fn find_in_word(word: [u8; 8], needle: u8) -> Option<usize> {
    // TODO: no loop. `u64::from_le_bytes` puts the first byte into the lowest
    // bits, on every kind of processor.
    todo!("find {needle} in {word:?} with {ONES:x} and {HIGH_BITS:x}")
}

/// The position of the first `needle`.
pub fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    // TODO: use find_in_word for blocks of 8, and don't forget the rest.
    todo!("find {needle} in {} bytes", haystack.len())
}

/// All lines that contain `needle`, without their line break. A line with
/// several matches appears once. An empty `needle` finds nothing.
pub fn grep<'a>(log: &'a [u8], needle: &[u8]) -> Vec<&'a [u8]> {
    // TODO
    todo!("find {needle:?} in {} bytes", log.len())
}
