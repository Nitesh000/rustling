// This file is finished.

use serde_json::Value;

use crate::client::Client;
use crate::types::error::Error;

/// Extra methods for [`Client`].
pub trait SendExt {
    /// Sends all messages and stops at the first error.
    fn send_all(&mut self, messages: &[Value]) -> Result<(), Error>;
}

impl SendExt for Client {
    fn send_all(&mut self, messages: &[Value]) -> Result<(), Error> {
        messages.iter().try_for_each(|m| self.send(m))
    }
}
