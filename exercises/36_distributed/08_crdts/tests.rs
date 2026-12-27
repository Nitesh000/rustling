use crdts::*;
use std::fmt::Debug;

fn merged<T: Merge + Clone>(a: &T, b: &T) -> T {
    let mut out = a.clone();
    out.merge(b);
    out
}

/// The three laws, for all combinations of the given states.
fn check_laws<T: Merge + Clone + PartialEq + Debug>(states: &[T]) {
    for a in states {
        assert_eq!(
            merged(a, a),
            *a,
            "a message that arrives twice must change nothing"
        );
        for b in states {
            assert_eq!(
                merged(a, b),
                merged(b, a),
                "the order must not matter\na: {a:?}\nb: {b:?}"
            );
            for c in states {
                assert_eq!(
                    merged(&merged(a, b), c),
                    merged(a, &merged(b, c)),
                    "the grouping must not matter"
                );
            }
        }
    }
}

#[test]
fn counters_add_up() {
    let mut a = Counter::default();
    a.add(1, 5);
    let mut b = a.clone();
    a.add(1, 1);
    b.add(2, 1);
    b.add(2, -3);
    assert_eq!((a.value(), b.value()), (6, 3));
    assert_eq!(
        merged(&a, &b).value(),
        4,
        "5 + 1 on one phone, + 1 - 3 on the other"
    );
    let mut c = Counter::default();
    c.add(3, -4);
    assert_eq!(c.value(), -4);
    check_laws(&[Counter::default(), a.clone(), b.clone(), merged(&a, &b), c]);
}

#[test]
fn the_last_writer_wins() {
    let mut a = Register::default();
    a.set(1, 10, "call me");
    a.set(1, 9, "too old");
    assert_eq!(*a.get(), "call me", "an older write must not win");
    let (mut b, mut c) = (a.clone(), a.clone());
    b.set(2, 11, "ring twice");
    c.set(3, 11, "ring once");
    assert_eq!(
        *merged(&b, &c).get(),
        "ring once",
        "at the same time the higher replica wins"
    );
    check_laws(&[Register::default(), a, b, c]);
}

#[test]
fn an_add_wins_against_a_remove_at_the_same_time() {
    let mut a = OrSet::default();
    a.add(1, "milk");
    let mut b = a.clone();
    a.remove(&"milk");
    b.add(2, "milk");
    assert!(!a.contains(&"milk"));
    let both = merged(&a, &b);
    assert!(
        both.contains(&"milk"),
        "b added it without knowing of the remove"
    );
    let mut later = both.clone();
    later.remove(&"milk");
    assert!(
        !merged(&later, &both).contains(&"milk"),
        "this remove has seen all adds, so an old copy must not bring it back"
    );
    check_laws(&[OrSet::default(), a, b, both, later]);
}

#[test]
fn removed_elements_can_come_back() {
    let mut a = OrSet::default();
    let mut old_copies = vec![];
    for round in 0..4 {
        a.add(1, "tea");
        assert!(a.contains(&"tea"), "round {round}");
        old_copies.push(a.clone());
        a.remove(&"tea");
        assert!(
            old_copies
                .iter()
                .all(|old| !merged(&a, old).contains(&"tea")),
            "round {round}: an old copy brings back the dead"
        );
        old_copies.push(a.clone());
    }
    a.add(1, "tea");
    assert!(
        old_copies
            .iter()
            .all(|old| merged(old, &a).contains(&"tea")),
        "the new tea gets lost: was a tag used twice?"
    );
    assert_eq!(a.iter().count(), 1);
}

#[test]
fn a_shared_cart() {
    let mut anna = Cart::default();
    anna.change(1, "milk", 1);
    anna.change(1, "eggs", 6);
    let mut ben = anna.clone();

    // Ben is in the tunnel.
    ben.change(2, "milk", 2);
    ben.remove(2, "eggs");
    ben.set_note(2, 100, "no plastic");
    anna.change(1, "milk", 1);
    anna.change(1, "bread", 1);
    anna.set_note(1, 90, "please hurry");

    let (a, b) = (merged(&anna, &ben), merged(&ben, &anna));
    assert_eq!(a, b, "both phones must show the same");
    assert_eq!(a.list(), [("bread", 1), ("milk", 4)]);
    assert_eq!(a.note(), "no plastic");

    let mut a = a;
    a.change(1, "eggs", 10);
    assert_eq!(
        a.list()[1],
        ("eggs", 10),
        "the six eggs from before were removed"
    );
    check_laws(&[Cart::default(), anna, ben, a]);
}

#[test]
fn phones_agree_after_any_exchange() {
    // A small random generator, so that every run is the same.
    let mut x = 12345_u64;
    let mut random = move |n: u64| {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (x >> 33) % n
    };
    let mut phones = vec![Cart::default(); 4];
    let mut late: Vec<Cart> = vec![];
    for step in 0..2000 {
        let me = random(4) as usize;
        let item = ["milk", "eggs", "tea"][random(3) as usize];
        match random(6) {
            0 | 1 => phones[me].change(me as u32, item, random(5) as i64 - 1),
            2 => phones[me].remove(me as u32, item),
            3 => phones[me].set_note(me as u32, random(50) + step, item),
            // Messages may be old when they arrive, and arrive several times.
            4 => late.push(phones[me].clone()),
            _ if late.is_empty() => {}
            _ => {
                let message = late[random(late.len() as u64) as usize].clone();
                phones[me].merge(&message);
            }
        }
    }
    let mut all = phones[0].clone();
    phones.iter().for_each(|p| all.merge(p));
    for phone in phones.iter().rev() {
        let mut one = phone.clone();
        phones.iter().rev().for_each(|p| one.merge(p));
        assert_eq!(
            one, all,
            "two phones have received everything and still differ"
        );
    }
}
