// The normal program uses the types of the standard library. The tests compile
// spin_lock.rs a second time, with the types of loom. Many libraries do this.
// You don't need to edit this.

mod spin_lock;
pub use spin_lock::*;

mod sync {
    pub use std::hint::spin_loop;
    pub use std::sync::atomic::AtomicBool;

    /// Like `std::cell::UnsafeCell`, but with the functions of loom's version.
    pub struct UnsafeCell<T>(std::cell::UnsafeCell<T>);

    impl<T> UnsafeCell<T> {
        pub fn new(value: T) -> Self {
            UnsafeCell(std::cell::UnsafeCell::new(value))
        }

        /// Reads through a raw pointer.
        pub fn with<R>(&self, f: impl FnOnce(*const T) -> R) -> R {
            f(self.0.get())
        }

        /// Writes through a raw pointer.
        pub fn with_mut<R>(&self, f: impl FnOnce(*mut T) -> R) -> R {
            f(self.0.get())
        }
    }
}
