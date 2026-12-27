// word_count: What is this text about? (one possible solution)

use std::collections::{HashMap, HashSet};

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

/// The rule for "what is a word" lives in this one place. If it changes, all
/// functions change together.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for piece in text.split_whitespace() {
        let word = piece.trim_matches(|c: char| !c.is_alphanumeric());
        if !word.is_empty() {
            out.push(word.to_lowercase());
        }
    }
    out
}

pub fn stats(text: &str) -> Stats {
    let words = words(text);
    let mut different = HashSet::new();
    let mut longest = "";
    for word in &words {
        different.insert(word);
        // `>` and not `>=`: in a draw the first word stays.
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    Stats {
        lines: text.lines().count(),
        words: words.len(),
        different: different.len(),
        longest: longest.to_string(),
    }
}

/// The `n` most frequent words with their number, most frequent first. Words
/// that are equally frequent are sorted from A to Z. Words in `ignore` (in
/// small letters) don't count.
pub fn top_words(text: &str, n: usize, ignore: &HashSet<&str>) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in words(text) {
        if !ignore.contains(word.as_str()) {
            *counts.entry(word).or_default() += 1;
        }
    }
    let mut ranking: Vec<(String, usize)> = counts.into_iter().collect();
    // The names are part of the comparison because the HashMap hands out its
    // elements in a random order.
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranking.truncate(n);
    ranking
}

/// The numbers of the lines that contain a word, counted from 1. Each line
/// appears once, even if the word is in it several times.
pub fn find_word(text: &str, word: &str) -> Vec<usize> {
    let wanted = word.to_lowercase();
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        // `line.contains(word)` would also find "art" in "start".
        if words(line).contains(&wanted) {
            found.push(i + 1);
        }
    }
    found
}
