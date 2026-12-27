// reexports: A tidy front door (one possible solution)

mod client;
mod ext;
mod types;

pub use client::Client;
pub use ext::SendExt;
pub use types::error::Error;

// `Client::send` takes a `serde_json::Value`, so the crate is part of our API.
pub use serde_json;

/// Everything that most users need: `use reexports::prelude::*;`
pub mod prelude {
    // Keep a prelude small. A name like `Error` would clash with other crates.
    pub use crate::{Client, SendExt};
}
