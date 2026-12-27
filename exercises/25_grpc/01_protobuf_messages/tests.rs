use protobuf_messages::{describe, encode};

/// What a sensor written in C sends. Each field starts with a byte that is
/// `number * 8 + kind`. Kind 0 is a number, kind 2 is a length and bytes.
const FROM_THE_ROOF: &[u8] = &[
    0x0A, 4, b'r', b'o', b'o', b'f', // field 1: "roof"
    0x10, 40, // field 2: humidity 40
    0x18, 9, // field 3: celsius -5, as sint32: 0, -1, 1, -2, 2 become 0, 1, 2, 3, 4
    0x22, 3, 7, 0xAC, 0x02, // field 4: the errors 7 and 300, packed into 3 bytes
];

#[test]
fn we_understand_the_sensors() {
    assert_eq!(describe(FROM_THE_ROOF).unwrap(), "roof: -5 C, humidity 40 %, 2 errors");
}

#[test]
fn the_sensors_understand_us() {
    assert_eq!(
        encode("roof", -5, Some(40), &[7, 300]),
        FROM_THE_ROOF,
        "compare with the comments in tests.rs"
    );
}

#[test]
fn unknown_is_not_zero() {
    let without = encode("cellar", 12, None, &[]);
    assert_eq!(describe(&without).unwrap(), "cellar: 12 C, humidity unknown, 0 errors");
    let zero = encode("desert", 45, Some(0), &[]);
    assert_eq!(
        describe(&zero).unwrap(),
        "desert: 45 C, humidity 0 %, 0 errors",
        "0 percent was measured"
    );
}

#[test]
fn missing_and_unknown_fields_are_fine() {
    assert_eq!(
        describe(&[]).unwrap(),
        ": 0 C, humidity unknown, 0 errors",
        "everything has a default"
    );
    let newer = [FROM_THE_ROOF, &[0x28, 1]].concat(); // plus a field 5 from a newer version
    assert_eq!(
        describe(&newer).unwrap(),
        "roof: -5 C, humidity 40 %, 2 errors",
        "we skip what we don't know"
    );
}

#[test]
fn a_cut_message_is_an_error() {
    assert!(describe(&FROM_THE_ROOF[..4]).is_err());
}
