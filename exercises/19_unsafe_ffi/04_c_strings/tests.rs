use std::ffi::c_char;
use std::ptr;

use c_strings::{FieldError, c_length, text_from_c, text_from_field, text_into_field};

#[test]
fn strlen_counts_bytes() {
    assert_eq!(c_length("hello").unwrap(), 5);
    assert_eq!(c_length("").unwrap(), 0, "an empty string is still a valid C string");
    assert_eq!(c_length("Zoë").unwrap(), 4, "strlen counts bytes, and ë has two");
    let long = "x".repeat(10_000);
    assert_eq!(c_length(&long).unwrap(), 10_000);
}

#[test]
fn a_zero_inside_is_an_error_and_not_a_shorter_string() {
    let err = c_length("admin\0.txt").expect_err("C would only see \"admin\"");
    assert_eq!(err.nul_position(), 5);
}

#[test]
fn reads_a_string_from_c() {
    // SAFETY: a c"..." literal ends with a zero byte.
    let text = unsafe { text_from_c(c"Grüße".as_ptr()) };
    assert_eq!(text.as_deref(), Some("Grüße"));
}

#[test]
fn null_is_none() {
    // SAFETY: the function allows null.
    assert_eq!(unsafe { text_from_c(ptr::null()) }, None, "C uses NULL for \"no text\"");
}

#[test]
fn strange_bytes_from_c_are_replaced() {
    let bytes = b"caf\xE9\0"; // "café" in Latin-1
    // SAFETY: the bytes end with a zero.
    let text = unsafe { text_from_c(bytes.as_ptr().cast::<c_char>()) };
    assert_eq!(text.as_deref(), Some("caf\u{FFFD}"), "C doesn't promise UTF-8");
}

#[test]
fn a_field_ends_at_the_first_zero() {
    assert_eq!(text_from_field(b"eth0\0\0\0\0"), Some("eth0"));
    assert_eq!(text_from_field(b"lo\0old!\0"), Some("lo"), "whatever is behind the first zero is garbage");
    assert_eq!(text_from_field(b"\0garbage"), Some(""));
}

#[test]
fn a_field_without_a_zero_is_refused() {
    assert_eq!(text_from_field(b"wlan0"), None, "reading on until a zero comes would leave the field");
    assert_eq!(text_from_field(b""), None);
    assert_eq!(text_from_field(b"\xFF\xFE\0"), None, "not UTF-8");
}

#[test]
fn writes_the_text_and_the_final_zero() {
    let mut field = [0xAA; 8];
    text_into_field("eth0", &mut field).unwrap();
    assert_eq!(&field[..5], b"eth0\0");
    assert_eq!(text_from_field(&field), Some("eth0"));
}

#[test]
fn the_final_zero_needs_space_too() {
    let mut field = [0xAA; 5];
    assert_eq!(text_into_field("eth0", &mut field), Ok(()), "4 letters and 1 zero fit into 5 bytes");
    assert_eq!(field, *b"eth0\0");

    let mut field = [0xAA; 5];
    assert_eq!(
        text_into_field("wlan0", &mut field),
        Err(FieldError::TooSmall { needed: 6 }),
        "5 letters fit, but then there is no room for the zero"
    );
    assert_eq!(field, [0xAA; 5], "an error must not change the field");
}

#[test]
fn never_writes_a_text_that_c_would_cut_off() {
    let mut field = [0xAA; 16];
    assert_eq!(text_into_field("a\0b", &mut field), Err(FieldError::ZeroInside));
    assert_eq!(field, [0xAA; 16], "an error must not change the field");
}
