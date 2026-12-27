// nom_parser: Parsers from small pieces
//
// Splitting text by hand gets messy with quotes and error messages. With nom,
// small parsers are combined into larger ones. A parser takes the input and
// returns `Ok((rest, value))`, or an error that holds the place of the problem:
//
//     fn hex(input: &str) -> IResult<&str, u32> {
//         preceded(tag("0x"), u32).parse(input)      // 0x, then a number
//     }
//
// Useful pieces: `char`, `take_while1`, `is_not` (text without some letters),
// `alt` (the first that fits), `opt`, `many0`, `preceded`, `delimited`,
// `separated_pair`, `recognize` (the text that a parser matched).
//
// After an error, `alt`, `opt` and `many0` go back and try something else.
// `cut(parser)` forbids that. Behind a comma there *must* be a tag, so an
// error there is the real one.
//
// Our service receives measurements as lines of text:
//
//     http.requests,method=GET,path="/a b" 12.5 1700000000
//     name          tags                   value time
//
// - Tags and the time (a u64) can be missing. One space is between the parts.
// - Names and keys start with a letter. Letters, digits, `_` and `.` follow.
//   Letters are ASCII letters.
// - A tag's value is one or more of these characters or `-`. Or it is in
//   quotes and may hold anything, also nothing. `\"` means a quote and `\\` a
//   backslash. Other backslashes are errors.
//
// YOUR TASK: write `parse_line`. The error has the column, counted in bytes
// from 1, of the first thing that doesn't fit.
//
// Check it:  cargo run -- check nom_parser
// Stuck?     cargo run -- hint nom_parser

use nom::IResult;
use nom::bytes::complete::take_while;
use nom::character::complete::satisfy;
use nom::combinator::recognize;
use nom::{Parser, sequence::pair};

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub name: String,
    pub tags: Vec<(String, String)>,
    pub value: f64,
    pub time: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub column: usize,
}

/// A name or a key, like `http.requests`.
fn name(input: &str) -> IResult<&str, &str> {
    let first = satisfy(|c| c.is_ascii_alphabetic());
    let others = take_while(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    recognize(pair(first, others)).parse(input)
}

pub fn parse_line(line: &str) -> Result<Sample, ParseError> {
    let start = name(line);
    todo!("parse the rest. The start gives {start:?}")
}
