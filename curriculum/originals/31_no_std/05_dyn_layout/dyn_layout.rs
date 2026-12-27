// dyn_layout: What the compiler makes of it
//
// Generics and `dyn` look similar, but the machine sees two different things.
//
// - `fn show<T: Show>(x: &T)` is a template. The compiler makes one copy for
//   each type that you use ("monomorphization"). Calls are direct and fast.
// - `&dyn Show` hides the type. It is a "fat" pointer: the address of the value,
//   and the address of a table (the vtable) with the size, the drop code and
//   the methods of the real type.
//
// Pointers to slices are fat too: address and length. The compiler knows the
// size of the thing behind a thin pointer, so it needs only the address.
//
// YOUR TASK: answer the questions without running code. A "word" is the size of
// a `usize`, 8 bytes on most computers.
//
// Check it:  cargo run -- check dyn_layout
// Stuck?     cargo run -- hint dyn_layout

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

/// How many words is a `&[u64; 4]`?
pub const WORDS_REF_ARRAY: usize = 0; // TODO

/// How many words is a `&[u64]`?
pub const WORDS_REF_SLICE: usize = 0; // TODO

/// How many words is a `&dyn Show`?
pub const WORDS_REF_DYN: usize = 0; // TODO

/// How many words is an `Option<Box<dyn Show>>`?
pub const WORDS_OPTION_BOX_DYN: usize = 0; // TODO

/// How many words is a `&&dyn Show`?
pub const WORDS_REF_REF_DYN: usize = 0; // TODO

/// How many words is a `&String`?
pub const WORDS_REF_STRING: usize = 0; // TODO

/// For `let shown: &dyn Show = &7u16;`, how many BYTES is
/// `size_of_val(shown)`?
pub const BYTES_VALUE_BEHIND_DYN: usize = 0; // TODO

/// How many BYTES is the closure `|| 42`, which captures nothing?
pub const BYTES_EMPTY_CLOSURE: usize = 99; // TODO

/// How many BYTES is the closure `move || a + b`, where both are a `u32`?
pub const BYTES_CLOSURE_TWO_U32: usize = 0; // TODO

/// A program calls `count_calls(1u8)`, then `count_calls("a")`. The function
/// exists twice in the finished program. What does the second call return?
pub const SECOND_CALL: u32 = 0; // TODO

/// Can you call `shown.size()` on a `&dyn Show`?
pub const CAN_CALL_SIZE_ON_DYN: bool = true; // TODO
