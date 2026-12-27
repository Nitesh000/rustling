// error_from: One error type for all steps
//
// A function with several steps meets several error types, but it can return
// only one. `?` helps: before it returns an error, it converts it with `From`.
//
//     impl From<ParseIntError> for MyError {
//         fn from(e: ParseIntError) -> MyError {
//             MyError::Number(e)
//         }
//     }
//
// With this, `text.parse::<u32>()?` works in every function that returns
// `Result<_, MyError>`.
//
// Keep the original error, and show it in `source()`. Tools that print errors
// follow this chain: "bad price: invalid digit found in string". The message
// of the outer error doesn't repeat the inner one, or it would appear twice.
//
// YOUR TASK: write the two `From` impls, `source`, and `read_sensor`.
//
// Check it:  cargo run -- check error_from
// Stuck?     cargo run -- hint error_from

use std::error::Error;
use std::fmt;
use std::num::ParseFloatError;
use std::str::Utf8Error;

#[derive(Debug)]
pub enum SensorError {
    /// The bytes are not text.
    Encoding(Utf8Error),
    /// The text is not a number.
    Number(ParseFloatError),
    /// The number can't be a temperature.
    OutOfRange(f64),
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SensorError::Encoding(_) => write!(f, "the sensor sent no text"),
            SensorError::Number(_) => write!(f, "the sensor sent no number"),
            SensorError::OutOfRange(n) => write!(f, "{n} degrees is impossible"),
        }
    }
}

impl Error for SensorError {
    /// The error that caused this one, if there is one.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // TODO
        None
    }
}

// TODO: From<Utf8Error> and From<ParseFloatError>

/// Reads what a sensor sent, for example the bytes of "21.5\n". Temperatures
/// from -90 to 60 degrees are possible.
///
/// `std::str::from_utf8(bytes)` turns bytes into a `&str`.
pub fn read_sensor(bytes: &[u8]) -> Result<f64, SensorError> {
    // TODO: use `?` for both steps
    todo!("read {bytes:?}")
}
