// memory_layout: How big is it?
//
// Before you share a struct with C, a file or a device, you need to know how
// it lies in memory. Three rules explain almost everything:
//
// - A value with alignment 4 (u32) starts at an address divisible by 4. The
//   gaps in front of it are called padding.
// - The size of a struct is a multiple of its biggest alignment.
// - `#[repr(C)]` keeps your order of fields, as C does. Without it, Rust may
//   put them in another order to save space.
//
// An enum also needs room to remember its variant. But if a type has bit
// patterns that are never valid, Rust uses one of those for `None`. A Box is
// never null, and a bool is only 0 or 1.
//
// YOUR TASK: first answer the questions with a number, WITHOUT running code.
// Paper helps. Then shrink `Packet` by changing the order of its fields.
//
// Check it:  cargo run -- check memory_layout
// Stuck?     cargo run -- hint memory_layout

#[repr(C)]
pub struct InC {
    pub kind: u8,
    pub length: u32,
    pub flags: u8,
}

pub struct InRust {
    pub kind: u8,
    pub length: u32,
    pub flags: u8,
}

#[repr(C, packed)]
pub struct Packed {
    pub kind: u8,
    pub length: u32,
    pub flags: u8,
}

/// At which byte does `length` start in `InC`?
pub const OFFSET_OF_LENGTH: usize = 0; // TODO

/// The size of `InC` in bytes.
pub const SIZE_IN_C: usize = 0; // TODO

/// The size of `InRust` in bytes, as today's compiler does it.
pub const SIZE_IN_RUST: usize = 0; // TODO

/// The size of `Packed` in bytes. "Packed" means no padding at all.
pub const SIZE_PACKED: usize = 0; // TODO

/// How many bytes is `Option<u32>` bigger than `u32`?
pub const EXTRA_FOR_OPTION_U32: usize = 99; // TODO

/// How many bytes is `Option<Box<u32>>` bigger than `Box<u32>`?
pub const EXTRA_FOR_OPTION_BOX: usize = 99; // TODO

/// How many bytes is `Option<bool>` bigger than `bool`?
pub const EXTRA_FOR_OPTION_BOOL: usize = 99; // TODO

/// Now 16 bytes, but 12 are enough. Keep all fields and the `repr(C)`.
#[repr(C)]
pub struct Packet {
    pub version: u8,
    pub sequence: u32,
    pub port: u16,
    pub checksum: u32,
    pub ttl: u8,
}
