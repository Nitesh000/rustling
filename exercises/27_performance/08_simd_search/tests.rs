use simd_search::{find_byte, find_in_word, grep};

#[test]
fn finds_in_one_word() {
    assert_eq!(find_in_word(*b"abcdefgh", b'a'), Some(0));
    assert_eq!(find_in_word(*b"abcdefgh", b'h'), Some(7));
    assert_eq!(find_in_word(*b"abcabcab", b'c'), Some(2), "the first match counts");
    assert_eq!(find_in_word(*b"abcdefgh", b'x'), None);
}

#[test]
fn every_byte_value_works() {
    for needle in 0..=255 {
        for place in 0..8 {
            // The neighbours of the needle differ from it by a single bit.
            let mut word = [needle ^ 1; 8];
            assert_eq!(find_in_word(word, needle), None, "{needle} in {word:?}");
            word[place] = needle;
            assert_eq!(find_in_word(word, needle), Some(place), "{needle} in {word:?}");
        }
    }
}

#[test]
fn finds_in_every_length() {
    for len in 0..40 {
        let mut haystack = vec![b'.'; len];
        assert_eq!(find_byte(&haystack, b'x'), None);
        for place in (0..len).rev() {
            haystack[place] = b'x';
            assert_eq!(find_byte(&haystack, b'x'), Some(place), "length {len}: blocks of 8, then the rest");
        }
    }
}

#[test]
fn grep_returns_whole_lines() {
    let log = b"INFO start\nERROR disk full\nINFO ok\nERROR net";
    assert_eq!(grep(log, b"ERROR"), [&b"ERROR disk full"[..], b"ERROR net"]);
    assert_eq!(grep(log, b"start"), [b"INFO start"]);
    assert!(grep(log, b"WARN").is_empty());
}

#[test]
fn grep_edge_cases() {
    assert_eq!(grep(b"no no no\nyes\n", b"no"), [b"no no no"], "one line, one result");
    assert_eq!(grep(b"a\n\na\n", b"a"), [b"a", b"a"]);
    assert!(grep(b"", b"a").is_empty());
    assert!(grep(b"abc\n", b"").is_empty());
}

#[test]
fn grep_agrees_with_the_simple_way() {
    // The same pseudo-random text every time, made of few letters.
    let mut state = 7_u32;
    let text: Vec<u8> = (0..5000)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            b"aab\n"[(state >> 16) as usize % 4]
        })
        .collect();
    let simple: Vec<&[u8]> = text.split(|&b| b == b'\n').filter(|line| line.windows(2).any(|w| w == b"ab")).collect();
    assert_eq!(grep(&text, b"ab"), simple);
}
