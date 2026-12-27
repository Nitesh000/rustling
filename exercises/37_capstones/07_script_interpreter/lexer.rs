//! From text to tokens.

use crate::ScriptError;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Text(String),
    Name(String),
    /// let fn return if else while print and or nil true false
    Keyword(&'static str),
    /// Operators and punctuation. The ones with two characters are == != <= >=
    Symbol(&'static str),
    End,
}

pub const KEYWORDS: [&str; 12] = [
    "let", "fn", "return", "if", "else", "while", "print", "and", "or", "nil", "true", "false",
];
/// The long ones come first, so that the first match is the right one.
pub const SYMBOLS: [&str; 20] = [
    "==", "!=", "<=", ">=", "=", "!", "<", ">", "+", "-", "*", "/", "%", "(", ")", "{", "}", ",",
    ";", ".",
];

/// Splits the text into tokens with their line numbers, which start at 1. The
/// last token is always `End`.
///
/// - Spaces and line breaks separate tokens, `#` starts a comment until the end
///   of the line.
/// - Numbers: digits, optionally a point and more digits.
/// - Names: letters, digits and `_`, not starting with a digit.
/// - Texts: in double quotes, with \n, \" and \\. They may contain line breaks.
///
/// Errors: "unexpected character '?'", "unknown escape '\q'", and "text without
/// end" in the line where the text begins.
pub fn tokens(source: &str) -> Result<Vec<(Token, usize)>, ScriptError> {
    todo!("split {source:?} with {KEYWORDS:?} and {SYMBOLS:?}")
}
