// c_strings: Text for C (one possible solution)

use std::ffi::{CStr, CString, NulError, c_char};

unsafe extern "C" {
    /// From the C library: the number of bytes before the first zero.
    fn strlen(s: *const c_char) -> usize;
}

/// Measures `text` with C's `strlen`. Text with a zero byte inside can't be a
/// C string and is an error.
pub fn c_length(text: &str) -> Result<usize, NulError> {
    // The variable keeps the CString alive until the end of the function.
    let c_text = CString::new(text)?;
    // SAFETY: `c_text` ends with a zero and lives longer than the call.
    Ok(unsafe { strlen(c_text.as_ptr()) })
}

/// Copies a string that C gave us. Null gives `None`. Bytes that aren't UTF-8
/// become the character U+FFFD, as in `String::from_utf8_lossy`.
///
/// # Safety
///
/// `ptr` must be null or point to a string that ends with a zero byte.
pub unsafe fn text_from_c(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: it isn't null, and the caller promises the zero at the end.
    let c_text = unsafe { CStr::from_ptr(ptr) };
    // An owned copy: we don't know how long C keeps its string.
    Some(c_text.to_string_lossy().into_owned())
}

/// Reads a name from a field of fixed size, as in many C structs: the text ends
/// at the first zero, and behind it may be garbage. `None` if there is no zero
/// or if the text isn't UTF-8.
pub fn text_from_field(field: &[u8]) -> Option<&str> {
    // Safe, because it looks for the zero only inside of the slice.
    // `CStr::from_ptr` would run past the end.
    CStr::from_bytes_until_nul(field).ok()?.to_str().ok()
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
    if text.as_bytes().contains(&0) {
        return Err(FieldError::ZeroInside);
    }
    let needed = text.len() + 1;
    if field.len() < needed {
        // Cutting the text would hide the problem, and could cut a character.
        return Err(FieldError::TooSmall { needed });
    }
    field[..text.len()].copy_from_slice(text.as_bytes());
    field[text.len()] = 0;
    Ok(())
}
