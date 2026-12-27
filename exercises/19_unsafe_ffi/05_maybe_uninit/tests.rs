use std::rc::Rc;

use maybe_uninit::StackVec;

#[test]
fn push_and_pop_like_a_vec() {
    let mut v = StackVec::<i32, 3>::new();
    assert_eq!(v.pop(), None, "a new list is empty");
    v.push(1).unwrap();
    v.push(2).unwrap();
    assert_eq!(v.as_slice(), [1, 2]);
    assert_eq!(v.pop(), Some(2));
    v.push(3).unwrap();
    assert_eq!(v.as_slice(), [1, 3], "push uses the place that pop freed");
}

#[test]
fn a_full_list_gives_the_value_back() {
    let mut v = StackVec::<String, 2>::new();
    v.push("a".to_string()).unwrap();
    v.push("b".to_string()).unwrap();
    assert_eq!(v.push("c".to_string()), Err("c".to_string()), "nothing may be lost or overwritten");
    assert_eq!(v.as_slice(), ["a", "b"]);
}

#[test]
fn capacity_zero_is_allowed() {
    let mut v = StackVec::<u8, 0>::new();
    assert_eq!(v.push(1), Err(1));
    assert_eq!(v.pop(), None);
    assert!(v.as_slice().is_empty());
}

#[test]
fn pop_hands_over_the_ownership() {
    let value = Rc::new(());
    let mut v = StackVec::<_, 2>::new();
    v.push(value.clone()).unwrap();
    let popped = v.pop();
    assert_eq!(Rc::strong_count(&value), 2, "the original and the popped one, no third copy");
    drop(v);
    assert_eq!(Rc::strong_count(&value), 2, "the list must not drop a value that it gave away");
    drop(popped);
    assert_eq!(Rc::strong_count(&value), 1);
}

#[test]
fn dropping_the_list_drops_what_is_still_inside() {
    let value = Rc::new(());
    let mut v = StackVec::<_, 4>::new();
    for _ in 0..3 {
        v.push(value.clone()).unwrap();
    }
    v.pop();
    assert_eq!(Rc::strong_count(&value), 3);
    drop(v);
    assert_eq!(
        Rc::strong_count(&value),
        1,
        "the values leaked: a MaybeUninit never drops its value, because it can't know if there is one"
    );
}

#[test]
fn works_with_values_that_own_memory() {
    let mut v = StackVec::<Vec<String>, 8>::new();
    for i in 0..8 {
        v.push(vec![format!("row {i}"); i]).unwrap();
    }
    assert_eq!(v.as_slice()[7].len(), 7);
    let last = v.pop().unwrap();
    drop(v);
    assert_eq!(last[6], "row 7", "a popped value lives on without the list");
}
