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
    let mut out = Vec::new();
    let mut line = 1;
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let start = line;
        let token = if c.is_whitespace() || c == '#' {
            let len = if c == '#' {
                rest.find('\n').unwrap_or(rest.len())
            } else {
                c.len_utf8()
            };
            line += usize::from(c == '\n');
            rest = &rest[len..];
            continue;
        } else if c.is_ascii_digit() {
            Token::Number(number(&mut rest))
        } else if c.is_alphabetic() || c == '_' {
            let word = take_while(&mut rest, |c| c.is_alphanumeric() || c == '_');
            match KEYWORDS.iter().find(|k| **k == word) {
                Some(keyword) => Token::Keyword(keyword),
                None => Token::Name(word.to_string()),
            }
        } else if c == '"' {
            Token::Text(text(&mut rest, &mut line)?)
        } else if let Some(symbol) = SYMBOLS.iter().find(|s| rest.starts_with(**s)) {
            rest = &rest[symbol.len()..];
            Token::Symbol(symbol)
        } else {
            return Err(ScriptError {
                line,
                message: format!("unexpected character '{c}'"),
            });
        };
        out.push((token, start));
    }
    out.push((Token::End, line));
    Ok(out)
}

/// Cuts the part off the front whose characters all pass the test.
fn take_while<'a>(rest: &mut &'a str, test: impl Fn(char) -> bool) -> &'a str {
    let end = rest.find(|c| !test(c)).unwrap_or(rest.len());
    let (word, tail) = rest.split_at(end);
    *rest = tail;
    word
}

fn number(rest: &mut &str) -> f64 {
    let whole = take_while(rest, |c| c.is_ascii_digit());
    let mut text = whole.to_string();
    // The point belongs to the number only if a digit follows.
    if let Some(after) = rest.strip_prefix('.')
        && after.starts_with(|c: char| c.is_ascii_digit())
    {
        *rest = after;
        text = format!("{whole}.{}", take_while(rest, |c| c.is_ascii_digit()));
    }
    text.parse().expect("digits with at most one point")
}

fn text(rest: &mut &str, line: &mut usize) -> Result<String, ScriptError> {
    let start = *line;
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    loop {
        match chars.next() {
            None => {
                return Err(ScriptError {
                    line: start,
                    message: "text without end".into(),
                });
            }
            Some('"') => break,
            Some('\\') => match chars.next() {
                Some('n') => out.push('\n'),
                Some(c @ ('"' | '\\')) => out.push(c),
                Some(c) => {
                    return Err(ScriptError {
                        line: *line,
                        message: format!("unknown escape '\\{c}'"),
                    });
                }
                None => {}
            },
            Some(c) => {
                *line += usize::from(c == '\n');
                out.push(c);
            }
        }
    }
    *rest = chars.as_str();
    Ok(out)
}
