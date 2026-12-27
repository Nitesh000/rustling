use std::collections::HashMap;

use derive_macro::{FromPairs, PairError};

#[derive(Debug, PartialEq, FromPairs)]
struct Server {
    host: String,
    #[pairs(rename = "tcp-port")]
    port: u16,
    /// Other attributes don't matter.
    #[allow(dead_code)]
    debug: bool,
}

#[derive(Debug, PartialEq, FromPairs)]
struct Range<T: PartialOrd, U>
where
    U: Clone,
{
    from: T,
    to: T,
    label: U,
}

#[derive(FromPairs)]
struct Nothing {}

fn pairs(list: &[(&str, &str)]) -> HashMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn fills_a_struct() {
    let pairs = pairs(&[("host", "localhost"), ("tcp-port", "8080"), ("debug", "true")]);
    let server = Server { host: "localhost".into(), port: 8080, debug: true };
    assert_eq!(Server::from_pairs(&pairs), Ok(server));
}

#[test]
fn a_missing_key_is_named() {
    let pairs = pairs(&[("host", "localhost"), ("port", "8080"), ("debug", "true")]);
    assert_eq!(
        Server::from_pairs(&pairs),
        Err(PairError::Missing { key: "tcp-port" }),
        "the field `port` was renamed, so its old name doesn't count",
    );
}

#[test]
fn a_bad_value_is_shown() {
    let pairs = pairs(&[("host", "localhost"), ("tcp-port", "http"), ("debug", "true")]);
    let error = PairError::Invalid { key: "tcp-port", value: "http".into() };
    assert_eq!(Server::from_pairs(&pairs), Err(error));
}

#[test]
fn generic_structs_work() {
    let pairs = pairs(&[("from", "1"), ("to", "2.5"), ("label", "x")]);
    let range: Range<f64, char> = Range::from_pairs(&pairs).unwrap();
    assert_eq!(range, Range { from: 1.0, to: 2.5, label: 'x' });
}

#[test]
fn a_struct_without_fields_works() {
    assert!(Nothing::from_pairs(&pairs(&[])).is_ok());
}

/// Many crates have a `Result` of their own, and nobody imports our trait here.
mod busy_caller {
    #![allow(dead_code)]
    type Result<T> = std::result::Result<T, ()>;
    struct String;
    struct HashMap;

    #[derive(derive_macro::FromPairs)]
    pub struct Point {
        pub x: i32,
    }
}

#[test]
fn the_generated_code_uses_full_paths() {
    let point = busy_caller::Point::from_pairs(&pairs(&[("x", "3")])).unwrap();
    assert_eq!(point.x, 3);
}
