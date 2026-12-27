// This file is finished. It includes the code that build.rs wrote.

include!(concat!(env!("OUT_DIR"), "/messages.rs"));

/// The message for an error code.
pub fn message(code: &str) -> Option<&'static str> {
    MESSAGES.iter().find(|(c, _)| *c == code).map(|(_, text)| *text)
}
