// This file is finished.

pub mod error {
    #[derive(Debug, PartialEq, Eq)]
    pub enum Error {
        /// The message was `null`.
        Empty,
    }
}
