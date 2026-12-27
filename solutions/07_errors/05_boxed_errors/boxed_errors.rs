// boxed_errors: The lost timeout (one possible solution)

use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct TimeoutError {
    pub seconds: u32,
}

impl fmt::Display for TimeoutError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "no answer after {} seconds", self.seconds)
    }
}

impl Error for TimeoutError {}

/// Says which file we wanted when an error happened.
#[derive(Debug)]
pub struct DownloadError {
    pub file: String,
    pub cause: Box<dyn Error>,
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "can't download {}", self.file)
    }
}

impl Error for DownloadError {
    // The default says "no cause", although we have one.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

/// Any function that gets the text of a file from the network.
pub type Fetch<'a> = dyn FnMut(&str) -> Result<String, Box<dyn Error>> + 'a;

/// Downloads a file with `fetch`, and adds the file name to an error.
pub fn download(
    file: &str,
    fetch: &mut Fetch,
) -> Result<String, Box<dyn Error>> {
    match fetch(file) {
        Ok(text) => Ok(text),
        // `e.to_string().into()` made a new error with the same text. It looked
        // the same in the log, but its type was gone. Pass on the error itself.
        Err(e) => Err(Box::new(DownloadError { file: file.to_string(), cause: e })),
    }
}

/// True if a timeout is the reason for an error, however deep it is inside.
pub fn is_timeout(error: &(dyn Error + 'static)) -> bool {
    // Somebody always wraps errors, so look at the whole chain.
    let mut current = Some(error);
    while let Some(e) = current {
        if e.is::<TimeoutError>() {
            return true;
        }
        current = e.source();
    }
    false
}

/// Tries up to `tries` times, but only as long as the errors are timeouts.
/// Returns the last error.
pub fn download_with_retry(
    file: &str,
    tries: u32,
    fetch: &mut Fetch,
) -> Result<String, Box<dyn Error>> {
    let mut attempt = 1;
    loop {
        match download(file, fetch) {
            Err(e) if attempt < tries && is_timeout(e.as_ref()) => attempt += 1,
            result => return result,
        }
    }
}
