// boxed_errors: The lost timeout
//
// `Box<dyn Error>` is a box for any error. Programs use it when they only want
// to report errors: `?` puts every error type into it, and
// `Err("some text".into())` makes a quick one.
//
// The original error is still inside, and you can ask for it:
//
//     if let Some(e) = error.downcast_ref::<TimeoutError>() { ... }
//
// And each error may have a cause, `error.source()`, which may have one too.
//
// Our downloader tries again after a timeout, because the next try may work.
// It gives up at once for all other errors. At least that is the plan: in
// production, it never tried again. Its error messages look good.
//
// YOUR TASK: find out why, and repair it. The messages must stay the same.
//
// Check it:  cargo run -- check boxed_errors
// Stuck?     cargo run -- hint boxed_errors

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

impl Error for DownloadError {}

/// Any function that gets the text of a file from the network.
pub type Fetch<'a> = dyn FnMut(&str) -> Result<String, Box<dyn Error>> + 'a;

/// Downloads a file with `fetch`, and adds the file name to an error.
pub fn download(
    file: &str,
    fetch: &mut Fetch,
) -> Result<String, Box<dyn Error>> {
    match fetch(file) {
        Ok(text) => Ok(text),
        Err(e) => Err(Box::new(DownloadError { file: file.to_string(), cause: e.to_string().into() })),
    }
}

/// True if a timeout is the reason for an error, however deep it is inside.
pub fn is_timeout(error: &(dyn Error + 'static)) -> bool {
    error.is::<TimeoutError>()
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
