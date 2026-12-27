// error_from: One error type for all steps (one possible solution)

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
        match self {
            SensorError::Encoding(e) => Some(e),
            SensorError::Number(e) => Some(e),
            // We found this problem ourselves, so nothing is behind it.
            SensorError::OutOfRange(_) => None,
        }
    }
}

impl From<Utf8Error> for SensorError {
    fn from(e: Utf8Error) -> SensorError {
        SensorError::Encoding(e)
    }
}

impl From<ParseFloatError> for SensorError {
    fn from(e: ParseFloatError) -> SensorError {
        SensorError::Number(e)
    }
}

/// Reads what a sensor sent, for example the bytes of "21.5\n". Temperatures
/// from -90 to 60 degrees are possible.
///
/// `std::str::from_utf8(bytes)` turns bytes into a `&str`.
pub fn read_sensor(bytes: &[u8]) -> Result<f64, SensorError> {
    let text = std::str::from_utf8(bytes)?;
    let degrees: f64 = text.trim().parse()?;
    // "NaN" is a valid f64 for `parse`. It is not inside any range, so asking
    // what is allowed also catches it. `degrees < -90.0 || degrees > 60.0`
    // would let it through.
    if !(-90.0..=60.0).contains(&degrees) {
        return Err(SensorError::OutOfRange(degrees));
    }
    Ok(degrees)
}
