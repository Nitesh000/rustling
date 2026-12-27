use std::mem::{offset_of, size_of};

use memory_layout::*;

/// Compares without printing the right number: try again instead of copying.
#[track_caller]
fn check(question: &str, answer: usize, real: usize, why: &str) {
    assert!(answer == real, "{question}: {answer} is not right. {why}");
}

#[test]
fn offset_of_length() {
    check(
        "OFFSET_OF_LENGTH",
        OFFSET_OF_LENGTH,
        offset_of!(InC, length),
        "`kind` takes byte 0. What is the next place that is divisible by 4?",
    );
}

#[test]
fn size_in_c() {
    check(
        "SIZE_IN_C",
        SIZE_IN_C,
        size_of::<InC>(),
        "In an array the next InC must be aligned too, so the size is rounded up to a multiple of 4.",
    );
}

#[test]
fn size_in_rust() {
    check(
        "SIZE_IN_RUST",
        SIZE_IN_RUST,
        size_of::<InRust>(),
        "Without repr(C) both u8 fields can stand next to each other. The size is still a multiple of 4.",
    );
}

#[test]
fn size_packed() {
    check("SIZE_PACKED", SIZE_PACKED, size_of::<Packed>(), "Just add the sizes of the fields.");
}

#[test]
fn extra_for_option_u32() {
    check(
        "EXTRA_FOR_OPTION_U32",
        EXTRA_FOR_OPTION_U32,
        size_of::<Option<u32>>() - size_of::<u32>(),
        "Every bit pattern is a valid u32, so the variant needs its own space. Remember the alignment.",
    );
}

#[test]
fn extra_for_option_box() {
    check(
        "EXTRA_FOR_OPTION_BOX",
        EXTRA_FOR_OPTION_BOX,
        size_of::<Option<Box<u32>>>() - size_of::<Box<u32>>(),
        "A Box is never null, so there is a free bit pattern for `None`.",
    );
}

#[test]
fn extra_for_option_bool() {
    check(
        "EXTRA_FOR_OPTION_BOOL",
        EXTRA_FOR_OPTION_BOOL,
        size_of::<Option<bool>>() - size_of::<bool>(),
        "A bool uses only the values 0 and 1 of its byte.",
    );
}

#[test]
fn packet_is_as_small_as_possible() {
    // This stops compiling when a field is missing or has another type.
    let p = Packet { version: 1u8, sequence: 2u32, port: 3u16, checksum: 4u32, ttl: 5u8 };
    assert_eq!((p.version, p.port, p.ttl), (1, 3, 5));
    assert_eq!(size_of::<Packet>(), 12, "the fields need 1 + 4 + 2 + 4 + 1 = 12 bytes, the rest is padding");
    assert_eq!(p.sequence + p.checksum, 6);
    assert_eq!(align_of::<Packet>(), 4, "don't use `packed`: references to its fields don't compile");
    // repr(C) places the fields in the order of the source.
    let sum_of_offsets = offset_of!(Packet, sequence) + offset_of!(Packet, checksum);
    assert!(sum_of_offsets % 4 == 0);
}
