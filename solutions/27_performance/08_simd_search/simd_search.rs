// simd_search: Many bytes in one step (one possible solution)

use memchr::memmem::Finder;
use memchr::{memchr, memrchr};

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

/// The position of the first `needle` within 8 bytes.
pub fn find_in_word(word: [u8; 8], needle: u8) -> Option<usize> {
    // Multiplying by ONES copies the needle into all 8 bytes.
    let v = u64::from_le_bytes(word) ^ (u64::from(needle) * ONES);
    let found = v.wrapping_sub(ONES) & !v & HIGH_BITS;
    // Every byte has 8 bits, so bit number / 8 is the byte number.
    (found != 0).then(|| found.trailing_zeros() as usize / 8)
}

/// The position of the first `needle`.
pub fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    let (words, rest) = haystack.as_chunks::<8>();
    for (i, &word) in words.iter().enumerate() {
        if let Some(at) = find_in_word(word, needle) {
            return Some(i * 8 + at);
        }
    }
    // Fewer than 8 bytes are left: the simple way is good enough.
    let at = rest.iter().position(|&b| b == needle)?;
    Some(words.len() * 8 + at)
}

/// All lines that contain `needle`, without their line break. A line with
/// several matches appears once. An empty `needle` finds nothing.
pub fn grep<'a>(log: &'a [u8], needle: &[u8]) -> Vec<&'a [u8]> {
    let mut lines = Vec::new();
    if needle.is_empty() {
        return lines;
    }
    // The finder prepares tables for the needle once, not for every search.
    let finder = Finder::new(needle);
    let mut from = 0;
    while let Some(at) = finder.find(&log[from..]) {
        let at = from + at;
        let start = memrchr(b'\n', &log[..at]).map_or(0, |i| i + 1);
        let end = memchr(b'\n', &log[at..]).map_or(log.len(), |i| at + i);
        lines.push(&log[start..end]);
        // Going on after the line, not after the match, avoids duplicates.
        from = (end + 1).min(log.len());
    }
    lines
}
