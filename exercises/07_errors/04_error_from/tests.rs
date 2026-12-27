use std::error::Error;
use std::num::ParseFloatError;
use std::str::Utf8Error;

use error_from::{SensorError, read_sensor};

#[test]
fn reads_temperatures() {
    assert_eq!(read_sensor(b"21.5\n").unwrap(), 21.5);
    assert_eq!(read_sensor(b" -90 ").unwrap(), -90.0);
    assert_eq!(read_sensor(b"60").unwrap(), 60.0);
}

#[test]
fn bytes_that_are_not_text() {
    let error = read_sensor(&[0xff, 0xfe]).unwrap_err();
    assert!(matches!(error, SensorError::Encoding(_)), "got {error:?}");
    let source = error.source().expect("source() must return the Utf8Error, or the reason is lost");
    assert!(source.is::<Utf8Error>());
}

#[test]
fn text_that_is_not_a_number() {
    for bytes in [&b"warm"[..], b"", b"21,5"] {
        let error = read_sensor(bytes).unwrap_err();
        assert!(matches!(error, SensorError::Number(_)), "got {error:?}");
        let source = error.source().expect("source() must return the ParseFloatError, or the reason is lost");
        assert!(source.is::<ParseFloatError>());
    }
}

#[test]
fn impossible_temperatures() {
    for bytes in [&b"60.1"[..], b"-91", b"inf"] {
        let error = read_sensor(bytes).unwrap_err();
        assert!(matches!(error, SensorError::OutOfRange(_)), "got {error:?}");
        assert!(error.source().is_none(), "no other error is behind this one");
    }
}

#[test]
fn not_a_number_is_not_a_temperature() {
    let result = read_sensor(b"NaN");
    assert!(
        matches!(result, Err(SensorError::OutOfRange(_))),
        "parse accepts \"NaN\", and every comparison with NaN is false. Got {result:?}"
    );
}

#[test]
fn both_errors_convert() {
    let e = "x".parse::<f64>().unwrap_err();
    assert!(matches!(SensorError::from(e), SensorError::Number(_)));
}
