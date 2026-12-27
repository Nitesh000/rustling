use associated_types::{Decoder, LineError, NoSeparator, Numbers, Pairs, decode_lines};

/// A decoder from another crate.
struct Flags;

impl Decoder for Flags {
    type Item = bool;
    type Error = String;

    fn decode(&self, line: &str) -> Result<bool, String> {
        match line {
            "on" => Ok(true),
            "off" => Ok(false),
            other => Err(format!("on or off, not {other}")),
        }
    }
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_string(), value.to_string())
}

const CONFIG: Pairs = Pairs { separator: '=' };

#[test]
fn pairs_are_split_and_trimmed() {
    assert_eq!(CONFIG.decode("name = Ada"), Ok(pair("name", "Ada")));
    assert_eq!(Pairs { separator: ':' }.decode("Host:example.com"), Ok(pair("Host", "example.com")));
    assert_eq!(CONFIG.decode("empty="), Ok(pair("empty", "")));
}

#[test]
fn only_the_first_separator_counts() {
    assert_eq!(CONFIG.decode("query = a=b"), Ok(pair("query", "a=b")), "values may contain the separator");
}

#[test]
fn pairs_without_separator_are_an_error() {
    assert_eq!(CONFIG.decode("name"), Err(NoSeparator));
}

#[test]
fn decode_lines_works_with_every_decoder() {
    assert_eq!(decode_lines(&Numbers, "1\n2\n-3"), Ok(vec![1, 2, -3]));
    assert_eq!(decode_lines(&CONFIG, "a=1\nb=2\n"), Ok(vec![pair("a", "1"), pair("b", "2")]));
    assert_eq!(decode_lines(&Flags, "on\noff"), Ok(vec![true, false]));
    assert_eq!(decode_lines(&Flags, ""), Ok(vec![]));
}

#[test]
fn errors_know_their_line() {
    assert_eq!(decode_lines(&CONFIG, "a=1\n\n  \nb\nc"), Err(LineError { line: 4, error: NoSeparator }), "empty lines are skipped, but they are lines");
    assert_eq!(
        decode_lines(&Flags, "maybe"),
        Err(LineError { line: 1, error: "on or off, not maybe".to_string() }),
        "the error of the decoder is kept"
    );
    assert_eq!(decode_lines(&Numbers, "1\nx").unwrap_err().line, 2);
}
