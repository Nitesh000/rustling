// The tests compile own_arc.rs a second time, with the atomics of loom.
// You don't need to edit this.

mod own_arc;
pub use own_arc::*;

mod sync {
    pub use std::sync::atomic::{AtomicUsize, fence};
}
