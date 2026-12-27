use leader_election::*;
use std::time::Duration;

const fn s(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// A node that gets the lease at once, without a delay in the network.
fn elect(service: &mut LockService, now: Duration) -> Node {
    let mut node = Node::default();
    let lease = service.acquire(now).expect("the lock is free");
    node.lease_granted(now, now, lease);
    node
}

#[test]
fn a_healthy_leader_stays_leader() {
    let mut service = LockService::new(s(10));
    let mut node = elect(&mut service, s(0));
    let token = node.token(s(1)).unwrap();
    for t in (5..100).step_by(5) {
        assert_eq!(
            service.acquire(s(t)),
            None,
            "the lease is valid, nobody else can get it"
        );
        assert!(service.renew(s(t), token), "renewed in time at {t} s");
        node.lease_granted(
            s(t),
            s(t),
            Lease {
                token,
                length: s(10),
            },
        );
        assert_eq!(node.token(s(t + 9)), Some(token));
    }
}

#[test]
fn a_dead_leader_is_replaced() {
    let mut service = LockService::new(s(10));
    let first = elect(&mut service, s(0));
    assert_eq!(service.acquire(s(9)), None);
    let second = elect(&mut service, s(10));
    assert_eq!(
        first.token(s(10)),
        None,
        "the first leader must know that its time is over"
    );
    assert!(second.token(s(10)) > first.token(s(9)), "tokens grow");
}

#[test]
fn a_lost_lease_can_not_be_renewed() {
    let mut service = LockService::new(s(10));
    let old = elect(&mut service, s(0)).token(s(0)).unwrap();
    assert!(
        !service.renew(s(10), old),
        "the lease has ended, and ended leases don't come back"
    );
    let new = elect(&mut service, s(11)).token(s(11)).unwrap();
    assert!(
        !service.renew(s(12), old),
        "somebody else is the leader now"
    );
    assert!(service.renew(s(20), new));
    assert!(!service.renew(s(21), new + 1), "nobody ever got this token");
    assert_eq!(
        service.acquire(s(29)),
        None,
        "the failed attempts changed nothing for the new leader"
    );
    assert!(
        service.acquire(s(30)).is_some(),
        "a refused renewal must not make the lease longer"
    );
}

#[test]
fn a_slow_answer_does_not_make_the_lease_longer() {
    let mut service = LockService::new(s(10));
    let mut slow = Node::default();
    // Sent at 0, granted at 1, but the answer needs until 8.
    let lease = service.acquire(s(1)).unwrap();
    slow.lease_granted(s(0), s(8), lease);
    assert_eq!(slow.token(s(9)), Some(lease.token));
    let other = elect(&mut service, s(11));
    assert!(other.token(s(11)).is_some());
    assert_eq!(
        slow.token(s(11)),
        None,
        "two nodes believe that they are the leader"
    );
    assert_eq!(
        slow.token(s(10)),
        None,
        "it can only be sure until 10: maybe the lease was granted at 0"
    );
}

#[test]
fn the_storage_stops_a_leader_that_wakes_up() {
    let mut service = LockService::new(s(10));
    let mut storage = Storage::default();
    let old = elect(&mut service, s(0));
    let token = old.token(s(9)).expect("still the leader at 9");
    storage.write(token, "bill 1 by old").unwrap();

    // Right here, between the check and the write, the old leader is paused.
    let new = elect(&mut service, s(12)).token(s(12)).unwrap();
    storage.write(new, "bill 2 by new").unwrap();

    // At 15 it wakes up and goes on with its next line.
    assert_eq!(
        storage.write(token, "bill 2 by old"),
        Err(WriteError::OldLeader),
        "the old leader writes over the new one"
    );
    assert_eq!(
        storage.write(token, "bill 3 by old"),
        Err(WriteError::OldLeader),
        "every time, not only once"
    );
    storage.write(new, "bill 3 by new").unwrap();
    assert_eq!(
        storage.rows,
        ["bill 1 by old", "bill 2 by new", "bill 3 by new"]
    );
}
