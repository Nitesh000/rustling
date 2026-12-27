use gossip::sim::Cluster;
use gossip::*;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::time::Duration;

const fn s(n: u64) -> Duration {
    Duration::from_secs(n)
}

fn digest(name: &str, generation: u64, beat: u64) -> Digest {
    Digest::from([(name.to_string(), Version { generation, beat })])
}

fn names(range: std::ops::Range<usize>) -> Vec<String> {
    let mut names: Vec<_> = range.map(|i| format!("n{i}")).collect();
    names.sort();
    names
}

#[track_caller]
fn everybody_sees(cluster: &Cluster, expected: &[String], when: &str) {
    for (name, view) in cluster.views() {
        assert_eq!(view, expected, "the view of {name} {when}");
    }
}

#[test]
fn only_a_growing_version_is_a_sign_of_life() {
    let mut a = Membership::new("a", 1, &[], s(10));
    a.merge(s(100), &digest("b", 1, 5));
    assert_eq!(a.alive(s(109)), ["a", "b"]);
    a.merge(s(109), &digest("b", 1, 5));
    a.merge(s(109), &digest("b", 1, 4));
    assert_eq!(
        a.alive(s(110)),
        ["a"],
        "old numbers travel through the cluster for long, b is dead anyway"
    );
    a.merge(s(111), &digest("b", 1, 6));
    assert_eq!(a.alive(s(111)), ["a", "b"], "a node may come back");
}

#[test]
fn a_restarted_node_is_newer_than_its_old_self() {
    let mut a = Membership::new("a", 1, &[], s(10));
    a.merge(s(0), &digest("b", 1, 5000));
    a.merge(s(20), &digest("b", 2, 1));
    assert_eq!(
        a.alive(s(20)),
        ["a", "b"],
        "generation 2 beats any heartbeat of generation 1"
    );
    a.merge(s(25), &digest("b", 1, 6000));
    assert_eq!(
        a.digest()["b"],
        Version {
            generation: 2,
            beat: 1
        }
    );
}

#[test]
fn the_digest_tells_everything() {
    let mut a = Membership::new("a", 3, &["seed"], s(10));
    a.beat();
    a.beat();
    a.merge(s(0), &digest("b", 1, 7));
    a.merge(s(0), &digest("a", 9, 9));
    let mut want = digest("a", 3, 2);
    want.extend(digest("b", 1, 7));
    assert_eq!(
        a.digest(),
        want,
        "ourselves with our own number, and b. A seed that never answered is not a member"
    );
}

#[test]
fn peers_are_different_and_never_ourselves() {
    let mut a = Membership::new("a", 1, &["a", "seed", "b"], s(10));
    a.merge(s(0), &digest("b", 1, 1));
    a.merge(s(0), &digest("c", 1, 1));
    let mut rng = StdRng::seed_from_u64(1);
    let mut all = a.pick_peers(&mut rng, 10);
    all.sort();
    assert_eq!(all, ["b", "c", "seed"]);
    let mut counts = std::collections::BTreeMap::new();
    for _ in 0..300 {
        let peers = a.pick_peers(&mut rng, 2);
        assert_eq!(peers.len(), 2);
        assert_ne!(
            peers[0], peers[1],
            "two messages to the same node are one wasted"
        );
        peers
            .into_iter()
            .for_each(|p| *counts.entry(p).or_insert(0) += 1);
    }
    assert!(
        counts.len() == 3 && counts.values().all(|n| *n > 120),
        "everybody must get a turn: {counts:?}"
    );
}

#[test]
fn a_cluster_finds_together_from_one_seed() {
    let mut cluster = Cluster::new(30, 1);
    cluster.run(15);
    everybody_sees(&cluster, &names(0..30), "after 15 seconds");
    assert!(
        cluster.messages <= 30 * 2 * 15,
        "at most two messages per node and second, however big the cluster is"
    );
}

#[test]
fn lost_messages_do_not_kill_anybody() {
    for seed in 0..5 {
        let mut cluster = Cluster::new(20, seed);
        cluster.loss = 20;
        cluster.run(30);
        for second in 30..150 {
            cluster.run(1);
            everybody_sees(
                &cluster,
                &names(0..20),
                &format!("at {second} s, seed {seed}, with 20 % loss"),
            );
        }
    }
}

#[test]
fn a_crash_is_noticed_and_a_restart_too() {
    let mut cluster = Cluster::new(10, 2);
    cluster.run(500);
    cluster.crash("n9");
    cluster.run(5);
    everybody_sees(
        &cluster,
        &names(0..10),
        "5 seconds after the crash: too early to be sure",
    );
    cluster.run(20);
    everybody_sees(&cluster, &names(0..9), "25 seconds after the crash");
    cluster.start("n9");
    cluster.run(10);
    everybody_sees(&cluster, &names(0..10), "10 seconds after the restart");
}

#[test]
fn both_halves_find_each_other_again() {
    let mut cluster = Cluster::new(10, 3);
    cluster.run(20);
    cluster.cut_off = names(5..10);
    cluster.run(60);
    let views = cluster.views();
    assert_eq!(
        views["n1"],
        names(0..5),
        "the view of n1 while the network is broken"
    );
    assert_eq!(
        views["n7"],
        names(5..10),
        "the view of n7 while the network is broken"
    );
    cluster.cut_off.clear();
    cluster.run(15);
    everybody_sees(&cluster, &names(0..10), "15 seconds after the repair");
}
