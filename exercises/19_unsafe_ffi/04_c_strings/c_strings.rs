// c_strings: Text for C
//
// A Rust `&str` is a pointer and a length. A C string is only a pointer, and
// the text ends at the first zero byte. So the two never convert for free:
//
//     CString   owned, you make it to GIVE text to C
//     &CStr     borrowed, you use it to READ text that comes from C
//     c"hello"  a literal of type &CStr
//
// A famous trap: this pointer is dead before `puts` can use it, because the
// CString is a temporary that is freed at the end of the line.
//
//     let p = CString::new("hello").unwrap().as_ptr();   // wrong!
//     unsafe { puts(p) };
//
// YOUR TASK: write the four functions.
//
// Check it:  cargo run -- check c_strings
// Stuck?     cargo run -- hint c_strings

use std::ffi::{NulError, c_char};

#[allow(dead_code)] // you will call it
unsafe extern "C" {
    /// From the C library: the number of bytes before the first zero.
    fn strlen(s: *const c_char) -> usize;
}

/// Measures `text` with C's `strlen`. Text with a zero byte inside can't be a
/// C string and is an error.
pub fn c_length(text: &str) -> Result<usize, NulError> {
    todo!("ask strlen about {text:?}")
}

/// Copies a string that C gave us. Null gives `None`. Bytes that aren't UTF-8
/// become the character U+FFFD, as in `String::from_utf8_lossy`.
///
/// # Safety
///
/// `ptr` must be null or point to a string that ends with a zero byte.
pub unsafe fn text_from_c(ptr: *const c_char) -> Option<String> {
    todo!("read the string at {ptr:p}")
}

/// Reads a name from a field of fixed size, as in many C structs: the text ends
/// at the first zero, and behind it may be garbage. `None` if there is no zero
/// or if the text isn't UTF-8.
pub fn text_from_field(field: &[u8]) -> Option<&str> {
    todo!("read the text in {field:?}")
}

#[derive(Debug, PartialEq)]
pub enum FieldError {
    /// The text has a zero byte inside.
    ZeroInside,
    /// The field needs at least this many bytes.
    TooSmall { needed: usize },
}

/// The other direction: writes `text` and the final zero into `field`. On an
/// error `field` stays as it was.
pub fn text_into_field(text: &str, field: &mut [u8]) -> Result<(), FieldError> {
    todo!("write {text:?} into {} bytes", field.len())
}
