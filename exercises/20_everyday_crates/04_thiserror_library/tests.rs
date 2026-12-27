use std::error::Error;
use std::io;

use thiserror_library::{PriceError, load, parse};

/// All messages from the error down to its first cause.
fn chain(err: &dyn Error) -> Vec<String> {
    let mut messages = vec![err.to_string()];
    let mut cause = err.source();
    while let Some(err) = cause {
        messages.push(err.to_string());
        cause = err.source();
    }
    messages
}

fn fail(text: &str) -> PriceError {
    parse(text.into()).expect_err("this price list is broken")
}

#[test]
fn good_lists_load() {
    let prices = parse("green tea 499\ncoffee 650\n".into()).unwrap();
    assert_eq!(prices["green tea"], 499);
    assert_eq!(prices.len(), 2);
}

#[test]
fn a_bad_price() {
    let err = fail("tea 499\ncoffee 650\nmilk 12x");
    assert_eq!(
        chain(&err),
        ["line 3: the price \"12x\" isn't a number", "invalid digit found in string"],
        "our message first, then the cause. The cause must not be repeated in our message"
    );
    assert!(matches!(err, PriceError::BadPrice { line: 3, .. }));
}

#[test]
fn errors_without_a_cause() {
    assert_eq!(chain(&fail("tea 499\n\n")), ["line 2: there is no price"]);
    assert_eq!(chain(&fail("tea 499\ntea 500")), ["the product \"tea\" appears twice"]);
}

#[test]
fn a_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("prices.txt");
    let err = load(&path).expect_err("the file doesn't exist");
    assert_eq!(err.to_string(), format!("can't open the price list {}", path.display()));
    let cause = err.source().expect("the io::Error is the cause").downcast_ref::<io::Error>();
    assert_eq!(cause.unwrap().kind(), io::ErrorKind::NotFound);
}

#[test]
fn wrong_encoding() {
    let err = parse(b"caf\xE9 300".to_vec()).expect_err("this is Latin-1");
    let chain = chain(&err);
    assert_eq!(chain[0], "the price list isn't valid UTF-8");
    assert_eq!(chain.len(), 2, "the FromUtf8Error is the cause: {chain:?}");
}

#[test]
fn fits_into_threads_and_boxes() {
    fn check<T: Error + Send + Sync + 'static>() {}
    check::<PriceError>(); // anyhow and Box<dyn Error + Send + Sync> need this
}
