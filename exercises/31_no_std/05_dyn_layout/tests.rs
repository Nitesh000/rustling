use dyn_layout::*;

/// Compares without printing the right number: try again instead of copying.
#[track_caller]
fn check(question: &str, answer: usize, real: usize, why: &str) {
    assert!(answer == real, "{question}: {answer} is not right. {why}");
}

fn words<T>() -> usize {
    size_of::<T>() / size_of::<usize>()
}

#[test]
fn ref_array() {
    let why = "The length is part of the type, so the pointer needs only the address.";
    check("WORDS_REF_ARRAY", WORDS_REF_ARRAY, words::<&[u64; 4]>(), why);
}

#[test]
fn ref_slice() {
    let why = "The type doesn't say how long the slice is, so the pointer must carry it.";
    check("WORDS_REF_SLICE", WORDS_REF_SLICE, words::<&[u64]>(), why);
}

#[test]
fn ref_dyn() {
    let why = "The address of the value, and the address of the vtable.";
    check("WORDS_REF_DYN", WORDS_REF_DYN, words::<&dyn Show>(), why);
}

#[test]
fn option_box_dyn() {
    let why = "A Box<dyn Show> is a fat pointer. None is stored as an address that is null.";
    check("WORDS_OPTION_BOX_DYN", WORDS_OPTION_BOX_DYN, words::<Option<Box<dyn Show>>>(), why);
}

#[test]
fn ref_ref_dyn() {
    let why = "What is behind the outer pointer? A fat pointer, and its size is known.";
    check("WORDS_REF_REF_DYN", WORDS_REF_REF_DYN, words::<&&dyn Show>(), why);
}

#[test]
fn ref_string() {
    let why = "A String is a struct of three words with a known size. Only &str is fat.";
    check("WORDS_REF_STRING", WORDS_REF_STRING, words::<&String>(), why);
}

#[test]
fn value_behind_dyn() {
    let shown: &dyn Show = &7u16;
    let why = "size_of_val looks into the vtable, and there is the size of the real type.";
    check("BYTES_VALUE_BEHIND_DYN", BYTES_VALUE_BEHIND_DYN, size_of_val(shown), why);
}

#[test]
fn closures() {
    let why = "A closure is a struct with one field for each captured value.";
    check("BYTES_EMPTY_CLOSURE", BYTES_EMPTY_CLOSURE, size_of_val(&|| 42), why);
    let (a, b) = (1u32, 2u32);
    let add = move || a + b;
    assert_eq!(add(), 3);
    check("BYTES_CLOSURE_TWO_U32", BYTES_CLOSURE_TWO_U32, size_of_val(&add), why);
}

#[test]
fn statics_in_generic_functions() {
    count_calls(1u8);
    let second = count_calls("a");
    assert!(
        SECOND_CALL == second,
        "SECOND_CALL: {SECOND_CALL} is not right. The code is copied for each type, but a static is only there once."
    );
}

#[test]
fn methods_that_need_the_type() {
    assert_eq!(7u16.size(), 2);
    let shown: [&dyn Show; 2] = [&7u16, &[0u64; 4]];
    assert_eq!(shown.map(|s| s.name()), ["u16", "four u64"]);
    // `shown[0].size()` gives: error: the `size` method cannot be invoked on a
    // trait object.
    let answer = std::hint::black_box(CAN_CALL_SIZE_ON_DYN);
    assert!(!answer, "CAN_CALL_SIZE_ON_DYN is not right. Look at the `where` of `size`: is the size of `dyn Show` known?");
}
