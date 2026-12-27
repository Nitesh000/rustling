//! The state machine: executes committed requests, on every node the same.

use crate::messages::{Command, Request};
use std::collections::HashMap;

/// The value of the key after the command. `None`: the key does not exist.
pub type Output = Option<String>;

#[derive(Debug, Default)]
pub struct KvStore {
    data: HashMap<String, String>,
    /// For each client the number of its last request and the answer to it.
    last: HashMap<u64, (u64, Output)>,
}

impl KvStore {
    /// Executes a request and returns the answer.
    ///
    /// A client that got no answer sends its request again, so the same request
    /// can be in the log twice. It must be executed only once, and the second
    /// time the answer is the stored one. Clients wait for an answer before
    /// they send the next request, so the last answer is enough. A number that
    /// is even older is ignored: the answer is `None`, nobody waits for it.
    pub fn apply(&mut self, request: &Request) -> Output {
        if let Some((number, output)) = self.last.get(&request.client)
            && request.number <= *number
        {
            return if request.number == *number {
                output.clone()
            } else {
                None
            };
        }
        let output = match &request.command {
            Command::Get { key } => self.data.get(key).cloned(),
            Command::Put { key, value } => {
                self.data.insert(key.clone(), value.clone());
                Some(value.clone())
            }
            Command::Append { key, text } => {
                let value = self.data.entry(key.clone()).or_default();
                value.push_str(text);
                Some(value.clone())
            }
        };
        // Reads too: the repetition of a read must not see a newer value than
        // the answer that the client may already have.
        self.last
            .insert(request.client, (request.number, output.clone()));
        output
    }
}
