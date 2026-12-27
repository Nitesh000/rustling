// The normal program uses the types of the standard library. The tests compile
// bounded_queue.rs a second time, with the types of loom. Many libraries do this.
// You don't need to edit this.

mod bounded_queue;
pub use bounded_queue::*;

mod sync {
    pub use std::sync::atomic::AtomicUsize;

    /// Like `std::cell::UnsafeCell`, but with the functions of loom's version.
    pub struct UnsafeCell<T>(std::cell::UnsafeCell<T>);

    impl<T> UnsafeCell<T> {
        pub fn new(value: T) -> Self {
            UnsafeCell(std::cell::UnsafeCell::new(value))
        }

        /// Writes through a raw pointer.
        pub fn with_mut<R>(&self, f: impl FnOnce(*mut T) -> R) -> R {
            f(self.0.get())
        }
    }
}
