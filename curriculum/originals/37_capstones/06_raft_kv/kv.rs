//! The state machine: executes committed requests, on every node the same.

use crate::messages::Request;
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
        todo!(
            "apply {request:?} to {:?}, last answers {:?}",
            self.data,
            self.last
        )
    }
}
