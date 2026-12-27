// ring_buffer: The last few bytes (one possible solution)

use std::collections::VecDeque;

use ring_buffer::Ring;

fn content<const N: usize>(ring: &Ring<N>) -> Vec<u8> {
    ring.iter().collect()
}

#[test]
fn all_places_can_be_used() {
    let mut ring = Ring::<3>::new();
    assert!(ring.is_empty() && !ring.is_full());
    for byte in [1, 2, 3] {
        assert_eq!(ring.push(byte), None);
    }
    assert!(ring.is_full() && !ring.is_empty());
    assert_eq!(ring.len(), 3);
    assert_eq!(content(&ring), [1, 2, 3]);
}

#[test]
fn a_full_ring_forgets_the_oldest() {
    let mut ring = Ring::<3>::new();
    let lost: Vec<_> = (1..=5).map(|byte| ring.push(byte)).collect();
    assert_eq!(lost, [None, None, None, Some(1), Some(2)]);
    assert_eq!(content(&ring), [3, 4, 5]);
    assert_eq!(ring.len(), 3);
    assert_eq!([ring.pop(), ring.pop(), ring.pop(), ring.pop()], [Some(3), Some(4), Some(5), None]);
}

#[test]
fn clear_starts_again() {
    let mut ring = Ring::<3>::new();
    for byte in 1..=4 {
        ring.push(byte);
    }
    ring.clear();
    assert!(ring.is_empty());
    assert_eq!(ring.pop(), None);
    ring.push(9);
    assert_eq!(content(&ring), [9]);
}

#[test]
fn a_ring_without_places() {
    let mut ring = Ring::<0>::new();
    assert_eq!(ring.push(1), Some(1));
    assert_eq!(ring.pop(), None);
}

/// A VecDeque is slower and needs a heap, but it is surely correct. Doing the
/// same with both finds bugs that nobody thought of.
#[test]
fn behaves_like_a_vec_deque() {
    let mut ring = Ring::<5>::new();
    let mut model = VecDeque::new();
    for step in 0..500u32 {
        if step * 7 % 11 < 6 {
            let byte = step as u8;
            let lost = if model.len() == 5 { model.pop_front() } else { None };
            model.push_back(byte);
            assert_eq!(ring.push(byte), lost, "push in step {step}");
        } else {
            assert_eq!(ring.pop(), model.pop_front(), "pop in step {step}");
        }
        assert_eq!(content(&ring), Vec::from(model.clone()), "after step {step}");
        assert_eq!(ring.len(), model.len());
    }
}
