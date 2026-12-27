// word_count: What is this text about?
//
// A small tool for writers: it reads a text and says how long it is and which
// words come up most often. You need almost everything from this chapter.
//
// Useful pieces:
//
//     text.lines()                             // the lines of a text
//     line.split_whitespace()                  // the words, spaces removed
//     word.trim_matches(|c: char| ...)         // cuts off characters at both ends
//     c.is_alphanumeric()                      // letter or digit, any language
//     word.to_lowercase()                      // a new String
//     HashSet::from(["the", "a"])              // fast `contains`
//
// What is a word? Split at white space, then cut off everything at both ends
// that is not a letter or digit. "(don't!)" is the word "don't", and "-" is no
// word at all. Big and small letters don't matter: count in small letters.
//
// YOUR TASK: write the three functions. It pays to write a helper that all
// of them can use.
//
// Check it:  cargo run -- check word_count
// Stuck?     cargo run -- hint word_count

use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    /// How many different words there are.
    pub different: usize,
    /// The longest word in characters, in small letters. The first one if
    /// several are equally long. Empty if there are no words.
    pub longest: String,
}

pub fn stats(text: &str) -> Stats {
    // TODO
    todo!("count {} bytes", text.len())
}

/// The `n` most frequent words with their number, most frequent first. Words
/// that are equally frequent are sorted from A to Z. Words in `ignore` (in
/// small letters) don't count.
pub fn top_words(text: &str, n: usize, ignore: &HashSet<&str>) -> Vec<(String, usize)> {
    // TODO
    todo!("find {n} words in {} bytes without {ignore:?}", text.len())
}

/// The numbers of the lines that contain a word, counted from 1. Each line
/// appears once, even if the word is in it several times.
pub fn find_word(text: &str, word: &str) -> Vec<usize> {
    // TODO
    todo!("search {word} in {} bytes", text.len())
}
