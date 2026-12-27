// struct_lifetimes: A struct that borrows (one possible solution)

/// A place in a text where a search word was found.
pub struct Match<'a> {
    text: &'a str,
    start: usize,
    end: usize,
}

impl<'a> Match<'a> {
    /// Finds the first place where `word` is in `text`.
    // The Match keeps `text` but only the length of `word`, so `word` has no
    // connection to the result.
    pub fn find(text: &'a str, word: &str) -> Option<Match<'a>> {
        let start = text.find(word)?;
        Some(Match { text, start, end: start + word.len() })
    }

    /// Everything before the word.
    // `&'a str` and not `&str`: the result is a part of the text, and it stays
    // valid when this Match is gone.
    pub fn before(&self) -> &'a str {
        &self.text[..self.start]
    }

    /// Everything after the word.
    pub fn after(&self) -> &'a str {
        &self.text[self.end..]
    }

    /// The text with stars around the word: "a *big* house".
    pub fn marked(&self) -> String {
        format!("{}*{}*{}", self.before(), &self.text[self.start..self.end], self.after())
    }
}
