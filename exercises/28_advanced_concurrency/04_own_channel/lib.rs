// The tests compile own_channel.rs a second time, with the types of loom.
// You don't need to edit this.

mod own_channel;
pub use own_channel::*;

mod sync {
    pub use std::sync::{Arc, Condvar, Mutex};
}
