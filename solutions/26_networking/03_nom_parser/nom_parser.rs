// nom_parser: Parsers from small pieces (one possible solution)

use nom::branch::alt;
use nom::bytes::complete::{escaped_transform, is_not, take_while, take_while1};
use nom::character::complete::{char, satisfy, u64};
use nom::combinator::{all_consuming, cut, map, opt, peek, recognize};
use nom::multi::many0;
use nom::number::complete::double;
use nom::sequence::{delimited, pair, preceded, separated_pair, terminated};
use nom::{Finish, IResult, Parser};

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

/// `"/a b"`. The quotes are not part of the result.
fn quoted(input: &str) -> IResult<&str, String> {
    let escape = alt((char('"'), char('\\')));
    // `escaped_transform` wants at least one character, so "" is a case of its own.
    let empty = map(peek(char('"')), |_| String::new());
    let text = alt((empty, escaped_transform(is_not("\\\""), '\\', escape)));
    // After the first quote it can't be anything else, so `cut`.
    preceded(char('"'), cut(terminated(text, char('"')))).parse(input)
}

fn bare(input: &str) -> IResult<&str, String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-');
    map(take_while1(allowed), String::from).parse(input)
}

/// `,method=GET`
fn tag_pair(input: &str) -> IResult<&str, (String, String)> {
    let pair = separated_pair(map(name, String::from), char('='), alt((quoted, bare)));
    preceded(char(','), cut(pair)).parse(input)
}

fn sample(input: &str) -> IResult<&str, Sample> {
    let value = delimited(char(' '), double, peek_end);
    let time = opt(preceded(char(' '), cut(u64)));
    map((name, many0(tag_pair), value, time), |(name, tags, value, time)| Sample {
        name: name.to_string(),
        tags,
        value,
        time,
    })
    .parse(input)
}

/// A number ends at a space or at the end of the line.
fn peek_end(input: &str) -> IResult<&str, ()> {
    if input.is_empty() { Ok((input, ())) } else { map(peek(char(' ')), |_| ()).parse(input) }
}

pub fn parse_line(line: &str) -> Result<Sample, ParseError> {
    // Without `all_consuming`, rubbish at the end of a line would be ignored.
    match all_consuming(sample).parse(line).finish() {
        Ok((_, sample)) => Ok(sample),
        // The error holds the rest of the input from the bad place on.
        Err(e) => Err(ParseError { column: line.len() - e.input.len() + 1 }),
    }
}
