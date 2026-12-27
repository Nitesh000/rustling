use logical_clocks::*;
use std::cmp::Ordering;

fn clock(counts: &[(&str, u64)]) -> VectorClock {
    let mut c = VectorClock::default();
    for (node, n) in counts {
        (0..*n).for_each(|_| c.tick(node));
    }
    c
}

#[test]
fn an_effect_is_later_than_its_cause() {
    let (mut shop, mut stock) = (Lamport::default(), Lamport::default());
    assert_eq!((shop.tick(), shop.tick(), shop.tick()), (1, 2, 3));
    assert_eq!(
        stock.receive(3),
        4,
        "the receiver was behind and jumps ahead"
    );
    assert_eq!(shop.receive(stock.tick()), 6);
    assert_eq!(
        stock.receive(1),
        6,
        "an old message never turns the clock back"
    );
}

#[test]
fn comparing_vector_clocks() {
    let cases = [
        (vec![("a", 1)], vec![("a", 2)], Some(Ordering::Less)),
        (vec![("a", 2)], vec![("a", 2)], Some(Ordering::Equal)),
        (
            vec![("a", 2), ("b", 1)],
            vec![("a", 2)],
            Some(Ordering::Greater),
        ),
        (vec![], vec![("b", 1)], Some(Ordering::Less)),
        (vec![("a", 2), ("b", 1)], vec![("a", 1), ("b", 2)], None),
        (vec![("a", 1)], vec![("b", 1)], None),
        (vec![("a", 1), ("c", 1)], vec![("a", 5), ("b", 5)], None),
    ];
    for (a, b, want) in cases {
        assert_eq!(
            clock(&a).partial_cmp(&clock(&b)),
            want,
            "{a:?} compared with {b:?}"
        );
        assert_eq!(
            clock(&b).partial_cmp(&clock(&a)),
            want.map(Ordering::reverse),
            "{b:?} compared with {a:?}"
        );
    }
}

#[test]
fn merging_takes_the_maximum() {
    let mut c = clock(&[("a", 3), ("b", 1)]);
    c.merge(&clock(&[("a", 1), ("b", 2), ("c", 1)]));
    assert_eq!(
        (c.get("a"), c.get("b"), c.get("c"), c.get("d")),
        (3, 2, 1, 0)
    );
}

#[test]
fn a_newer_version_replaces_the_older_one() {
    let mut v = Versions::default();
    v.put(clock(&[("a", 1)]), "milk");
    v.put(clock(&[("a", 1), ("b", 1)]), "milk, eggs");
    assert_eq!(v.read().1, ["milk, eggs"]);
    v.put(clock(&[("a", 1)]), "milk");
    v.put(clock(&[("a", 1), ("b", 1)]), "milk, eggs");
    assert_eq!(
        v.read().1,
        ["milk, eggs"],
        "late and repeated messages change nothing"
    );
}

#[test]
fn concurrent_writes_are_both_kept_until_somebody_merges_them() {
    let mut v = Versions::default();
    v.put(clock(&[("a", 1)]), "milk");
    // Two people read "milk" and change it at the same time, on two servers.
    v.put(clock(&[("a", 2)]), "milk, tea");
    v.put(clock(&[("a", 1), ("b", 1)]), "milk, eggs");
    let (mut seen, mut values) = v.read();
    values.sort();
    assert_eq!(
        values,
        ["milk, eggs", "milk, tea"],
        "no write may get lost without a word"
    );

    seen.tick("b");
    v.put(seen, "milk, eggs, tea");
    assert_eq!(
        v.read().1,
        ["milk, eggs, tea"],
        "the merged version knows both and replaces both"
    );
    v.put(clock(&[("a", 2)]), "milk, tea");
    assert_eq!(v.read().1, ["milk, eggs, tea"]);
}

#[test]
fn replicas_agree_whatever_the_order() {
    let writes = [
        (clock(&[("a", 1)]), 1),
        (clock(&[("a", 2)]), 2),
        (clock(&[("a", 1), ("b", 1)]), 3),
        (clock(&[("c", 1)]), 4),
        (clock(&[("a", 2), ("c", 1)]), 5),
    ];
    for first in 0..5 {
        for step in 1..5 {
            let mut v = Versions::default();
            for i in 0..5 {
                let (clock, value) = writes[(first + i * step) % 5].clone();
                v.put(clock, value);
            }
            let mut values = v.read().1;
            values.sort();
            assert_eq!(values, [3, 5], "order: start {first}, step {step}");
        }
    }
}
