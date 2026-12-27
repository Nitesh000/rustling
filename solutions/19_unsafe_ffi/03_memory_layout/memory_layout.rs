// memory_layout: How big is it? (one possible solution)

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

/// kind, then 3 bytes of padding, then length.
pub const OFFSET_OF_LENGTH: usize = 4;

/// 1 + 3 padding + 4 + 1 = 9, rounded up to a multiple of 4. Without the
/// padding at the end, the second element of an `[InC; 2]` would be misaligned.
pub const SIZE_IN_C: usize = 12;

/// length, kind, flags, 2 bytes of padding. The compiler makes no promise about
/// this order. Never rely on it outside of the program.
pub const SIZE_IN_RUST: usize = 8;

/// 1 + 4 + 1. The price: `length` is misaligned, so `&packed.length` doesn't
/// compile. You can only copy the value out.
pub const SIZE_PACKED: usize = 6;

/// One byte would be enough for the variant, but the size has to be a multiple
/// of 4 again.
pub const EXTRA_FOR_OPTION_U32: usize = 4;

/// `None` is the null pointer. This is guaranteed, and it is why C functions
/// that return a nullable pointer can be declared with `Option<...>`.
pub const EXTRA_FOR_OPTION_BOX: usize = 0;

/// `None` is stored as a byte that is neither 0 nor 1.
pub const EXTRA_FOR_OPTION_BOOL: usize = 0;

/// Now 12 bytes. The rule of thumb: sort by alignment, the biggest first.
#[repr(C)]
pub struct Packet {
    pub sequence: u32,
    pub checksum: u32,
    pub port: u16,
    pub version: u8,
    pub ttl: u8,
}
