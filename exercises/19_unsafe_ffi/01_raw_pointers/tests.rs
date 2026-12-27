use raw_pointers::{position_of, sum_raw, swap_raw};

#[test]
fn sum_raw_adds_every_number() {
    let nums = [1, -2, 30, 400];
    // SAFETY: the pointer and the length come from the same array.
    assert_eq!(unsafe { sum_raw(nums.as_ptr(), nums.len()) }, 429);
    // SAFETY: the last two elements are inside the array.
    assert_eq!(unsafe { sum_raw(nums.as_ptr().add(2), 2) }, 430, "only the last two");
}

#[test]
fn sum_raw_accepts_null_for_an_empty_list() {
    // SAFETY: the length is 0, so any pointer is allowed.
    let sum = unsafe { sum_raw(std::ptr::null(), 0) };
    assert_eq!(sum, 0, "C code often sends (NULL, 0) for an empty list");
}

#[test]
fn sum_raw_does_not_overflow() {
    let nums = [i32::MAX; 3];
    // SAFETY: the pointer and the length come from the same array.
    let sum = unsafe { sum_raw(nums.as_ptr(), nums.len()) };
    assert_eq!(sum, 3 * i64::from(i32::MAX), "add the numbers as i64");
}

#[test]
fn swap_raw_works_for_types_that_own_memory() {
    let mut a = String::from("left");
    let mut b = String::from("right");
    // SAFETY: both pointers come from live, exclusive references.
    unsafe { swap_raw(&mut a, &mut b) };
    assert_eq!((a.as_str(), b.as_str()), ("right", "left"));
}

#[test]
fn swap_raw_with_itself_changes_nothing() {
    let mut a = String::from("same");
    let p: *mut String = &mut a;
    // SAFETY: p is valid, and the function allows equal pointers.
    unsafe { swap_raw(p, p) };
    assert_eq!(a, "same");
}

#[test]
fn position_of_compares_addresses_and_not_values() {
    let sevens = [7, 7, 7];
    assert_eq!(position_of(&sevens, &sevens[2]), Some(2), "all values are equal, only the address differs");
    let elsewhere = 7;
    assert_eq!(position_of(&sevens, &elsewhere), None, "an equal number outside of the slice");
}

#[test]
fn position_of_works_without_partial_eq() {
    struct Job;
    let jobs = [(Job, 1u8), (Job, 2)];
    assert_eq!(position_of(&jobs, &jobs[1]), Some(1));
    assert_eq!(position_of(&jobs[..1], &jobs[1]), None, "just behind the end of the slice");
}
