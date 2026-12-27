// This file is finished.

use serde_json::Value;

use crate::types::error::Error;

/// Sends JSON messages. This one only counts them.
#[derive(Debug, Default)]
pub struct Client {
    pub sent: usize,
}

impl Client {
    pub fn send(&mut self, message: &Value) -> Result<(), Error> {
        if message.is_null() {
            return Err(Error::Empty);
        }
        self.sent += 1;
        Ok(())
    }
}
