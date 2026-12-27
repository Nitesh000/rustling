// dyn_layout: What the compiler makes of it (one possible solution)

use std::sync::atomic::{AtomicU32, Ordering};

pub trait Show {
    fn name(&self) -> &'static str;

    fn size(&self) -> usize
    where
        Self: Sized,
    {
        size_of::<Self>()
    }
}

impl Show for u16 {
    fn name(&self) -> &'static str {
        "u16"
    }
}

impl Show for [u64; 4] {
    fn name(&self) -> &'static str {
        "four u64"
    }
}

/// Returns how often it was called. There is one `static` in the source code.
pub fn count_calls<T>(_: T) -> u32 {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    CALLS.fetch_add(1, Ordering::Relaxed) + 1
}

/// The type says that there are 4, so the address is enough.
pub const WORDS_REF_ARRAY: usize = 1;

/// Address and length.
pub const WORDS_REF_SLICE: usize = 2;

/// Address and vtable. In C++ the table is stored in the object instead. In
/// Rust a u16 stays a u16, and only the pointer grows.
pub const WORDS_REF_DYN: usize = 2;

/// The address in a Box is never null, and `None` uses that.
pub const WORDS_OPTION_BOX_DYN: usize = 2;

/// A thin pointer to a fat one. Libraries for C use this trick, because C has
/// only thin pointers: `Box<Box<dyn Fn()>>` fits into a `void *`.
pub const WORDS_REF_REF_DYN: usize = 1;

/// Length and capacity are in the String itself.
pub const WORDS_REF_STRING: usize = 1;

/// The size comes from the vtable of u16.
pub const BYTES_VALUE_BEHIND_DYN: usize = 2;

/// No fields, no bytes. Passing such a closure costs nothing at all.
pub const BYTES_EMPTY_CLOSURE: usize = 0;

/// Two fields of 4 bytes.
pub const BYTES_CLOSURE_TWO_U32: usize = 8;

/// All copies share the static. If you want a counter for each type, a static
/// in a generic function is a trap.
pub const SECOND_CALL: u32 = 2;

/// `where Self: Sized` keeps a method out of the vtable. Traits like Iterator
/// do this for `map` and friends, so that `dyn Iterator` is still possible.
pub const CAN_CALL_SIZE_ON_DYN: bool = false;
