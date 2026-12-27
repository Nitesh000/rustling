use raft_kv::kv::KvStore;
use raft_kv::messages::{Command, Disk, Entry, Message, Request};
use raft_kv::sim::Cluster;
use raft_kv::{HEARTBEAT, MAX_TIMEOUT, MIN_TIMEOUT, Raft, Role};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

fn get(key: &str) -> Command {
    Command::Get { key: key.into() }
}

fn put(key: &str, value: &str) -> Command {
    Command::Put {
        key: key.into(),
        value: value.into(),
    }
}

fn append(key: &str, text: &str) -> Command {
    Command::Append {
        key: key.into(),
        text: text.into(),
    }
}

fn request(number: u64, command: Command) -> Request {
    Request {
        client: 1,
        number,
        command,
    }
}

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

// ---------- The state machine ----------

#[test]
fn kv_executes_commands() {
    let mut kv = KvStore::default();
    assert_eq!(kv.apply(&request(1, get("a"))), None);
    assert_eq!(kv.apply(&request(2, append("a", "x"))), some("x"));
    assert_eq!(kv.apply(&request(3, append("a", "y"))), some("xy"));
    assert_eq!(kv.apply(&request(4, put("a", "z"))), some("z"));
    assert_eq!(kv.apply(&request(5, get("a"))), some("z"));
}

#[test]
fn kv_executes_a_repeated_request_once() {
    let mut kv = KvStore::default();
    let first = request(1, append("a", "x"));
    assert_eq!(kv.apply(&first), some("x"));
    let other = Request {
        client: 2,
        number: 1,
        command: append("a", "y"),
    };
    assert_eq!(
        kv.apply(&other),
        some("xy"),
        "each client counts for itself"
    );
    assert_eq!(
        kv.apply(&first),
        some("x"),
        "the repetition gets the answer from the first time"
    );
    kv.apply(&request(2, get("a")));
    assert_eq!(kv.apply(&first), None, "an even older request");
    assert_eq!(
        kv.apply(&request(3, get("a"))),
        some("xy"),
        "nothing was executed twice"
    );
}

// ---------- One server, message by message ----------

/// A log whose entries have these terms.
fn log(terms: &[u64]) -> Vec<Entry> {
    terms
        .iter()
        .map(|&term| Entry {
            term,
            request: None,
        })
        .collect()
}

/// Node 0 of a cluster, with this term and log on its disk.
fn node(nodes: usize, term: u64, terms: &[u64]) -> Raft {
    Raft::new(
        0,
        nodes,
        Disk {
            term,
            voted_for: None,
            log: log(terms),
        },
        1,
    )
}

fn terms(raft: &Raft) -> Vec<u64> {
    raft.disk().log.iter().map(|entry| entry.term).collect()
}

/// Lets the time run until the node starts an election.
fn campaign(raft: &mut Raft) -> u32 {
    let term = raft.term();
    for ticks in 1..=MAX_TIMEOUT {
        raft.tick();
        if raft.term() > term {
            return ticks;
        }
    }
    panic!("no election within {MAX_TIMEOUT} ticks without a leader");
}

fn lead(raft: &mut Raft, voters: &[usize]) {
    campaign(raft);
    let term = raft.term();
    for &voter in voters {
        raft.step(
            voter,
            Message::Vote {
                term,
                granted: true,
            },
        );
    }
    assert_eq!(raft.role(), Role::Leader, "{voters:?} have voted for it");
}

/// Delivers one message and returns the only answer to it.
fn answer(raft: &mut Raft, from: usize, message: Message) -> Message {
    raft.take_messages();
    raft.step(from, message);
    let mut out = raft.take_messages();
    assert_eq!(out.len(), 1, "expected one answer: {out:?}");
    assert_eq!(out[0].0, from, "the answer goes to the sender");
    out.remove(0).1
}

fn wants_vote(term: u64, last_index: u64, last_term: u64) -> Message {
    Message::RequestVote {
        term,
        last_index,
        last_term,
    }
}

fn entries(term: u64, prev: (u64, u64), new: &[u64], commit: u64) -> Message {
    Message::Append {
        term,
        prev_index: prev.0,
        prev_term: prev.1,
        entries: log(new),
        commit,
    }
}

fn vote(term: u64, granted: bool) -> Message {
    Message::Vote { term, granted }
}

fn reply(term: u64, success: bool, index: u64) -> Message {
    Message::AppendReply {
        term,
        success,
        index,
    }
}

#[test]
fn election_starts_after_silence() {
    let mut raft = node(3, 4, &[1, 4]);
    let ticks = campaign(&mut raft);
    assert!(ticks >= MIN_TIMEOUT, "after only {ticks} ticks");
    assert_eq!(
        (raft.role(), raft.term(), raft.disk().voted_for),
        (Role::Candidate, 5, Some(0))
    );
    let ask = wants_vote(5, 2, 4);
    assert_eq!(raft.take_messages(), [(1, ask.clone()), (2, ask)]);
    campaign(&mut raft);
    assert_eq!(raft.term(), 6, "nobody won, so it tries again");
}

#[test]
fn election_needs_a_majority_of_different_nodes() {
    let mut raft = node(5, 0, &[]);
    campaign(&mut raft);
    raft.step(1, vote(1, true));
    raft.step(1, vote(1, true));
    raft.step(2, vote(1, false));
    raft.step(3, vote(0, true));
    assert_eq!(
        raft.role(),
        Role::Candidate,
        "two votes of five: itself and node 1, whose vote arrived twice"
    );
    raft.step(4, vote(1, true));
    assert_eq!(raft.role(), Role::Leader);
    raft.step(3, vote(1, true));
    assert_eq!(
        terms(&raft),
        [1],
        "a late vote must not start the term again"
    );
}

#[test]
fn election_of_a_single_node() {
    let mut raft = node(1, 0, &[]);
    campaign(&mut raft);
    assert_eq!(
        (raft.role(), raft.commit()),
        (Role::Leader, 1),
        "it is its own majority"
    );
    raft.propose(request(1, put("a", "1")));
    assert_eq!(raft.commit(), 2);
}

#[test]
fn election_one_vote_per_term() {
    let mut raft = node(3, 0, &[]);
    assert_eq!(answer(&mut raft, 1, wants_vote(1, 0, 0)), vote(1, true));
    assert_eq!(
        raft.disk().voted_for,
        Some(1),
        "the vote must be on the disk, or a restart would vote twice"
    );
    assert_eq!(
        answer(&mut raft, 2, wants_vote(1, 0, 0)),
        vote(1, false),
        "the vote of term 1 is gone"
    );
    assert_eq!(
        answer(&mut raft, 1, wants_vote(1, 0, 0)),
        vote(1, true),
        "the same candidate may ask again"
    );
    assert_eq!(
        answer(&mut raft, 2, wants_vote(2, 0, 0)),
        vote(2, true),
        "a new term is a new vote"
    );
    assert_eq!(
        answer(&mut raft, 1, wants_vote(1, 9, 9)),
        vote(2, false),
        "an old term"
    );
}

#[test]
fn election_never_votes_for_an_older_log() {
    for (index, term, granted) in [
        (2, 3, true),
        (3, 3, true),
        (1, 4, true),
        (1, 3, false),
        (9, 2, false),
        (0, 0, false),
    ] {
        let mut raft = node(3, 3, &[1, 3]);
        assert_eq!(
            answer(&mut raft, 1, wants_vote(5, index, term)),
            vote(5, granted),
            "our log ends with index 2, term 3. The one of the candidate with index {index}, term {term}"
        );
    }
}

#[test]
fn election_a_leader_says_so_at_once() {
    let mut raft = node(3, 1, &[1]);
    campaign(&mut raft);
    raft.take_messages();
    raft.step(1, vote(2, true));
    let hello = entries(2, (1, 1), &[2], 0);
    assert_eq!(
        raft.take_messages(),
        [(1, hello.clone()), (2, hello)],
        "with a first entry of its own term"
    );
    for _ in 0..HEARTBEAT {
        raft.tick();
    }
    assert_eq!(raft.take_messages().len(), 2, "the heartbeat");
}

#[test]
fn election_a_higher_term_ends_everything() {
    let mut raft = node(3, 0, &[]);
    lead(&mut raft, &[1]);
    raft.step(2, reply(7, false, 0));
    assert_eq!(
        (raft.role(), raft.term(), raft.disk().voted_for),
        (Role::Follower, 7, None)
    );
    raft.take_messages();
    assert!(
        campaign(&mut raft) >= MIN_TIMEOUT,
        "the old leader has to wait like everybody else"
    );

    let term = raft.term();
    raft.step(1, entries(term, (0, 0), &[term], 0));
    assert_eq!(
        raft.role(),
        Role::Follower,
        "somebody else has won this term"
    );
}

#[test]
fn election_heartbeats_keep_a_follower_quiet() {
    let mut raft = node(3, 1, &[]);
    for _ in 0..100 {
        (1..MIN_TIMEOUT).for_each(|_| raft.tick());
        raft.step(1, entries(1, (0, 0), &[], 0));
    }
    assert_eq!((raft.role(), raft.term()), (Role::Follower, 1));
}

#[test]
fn log_a_follower_takes_entries_over() {
    let mut raft = node(3, 1, &[]);
    assert_eq!(
        answer(&mut raft, 1, entries(1, (0, 0), &[1, 1], 0)),
        reply(1, true, 2)
    );
    assert_eq!(
        answer(&mut raft, 1, entries(1, (2, 1), &[1], 2)),
        reply(1, true, 3)
    );
    assert_eq!((terms(&raft), raft.commit()), (vec![1, 1, 1], 2));
    assert_eq!(raft.take_committed().len(), 2);
    assert_eq!(
        raft.take_committed().len(),
        0,
        "each entry is executed once"
    );
}

#[test]
fn log_a_gap_or_a_conflict_is_refused() {
    let mut raft = node(3, 3, &[1, 1]);
    assert_eq!(
        answer(&mut raft, 1, entries(3, (5, 3), &[3], 5)),
        reply(3, false, 2),
        "our log ends at 2"
    );
    assert_eq!(
        answer(&mut raft, 1, entries(3, (2, 2), &[3], 5)),
        reply(3, false, 1),
        "entry 2 has another term, try before it"
    );
    assert_eq!(raft.commit(), 0, "nothing is confirmed yet");
    assert_eq!(
        answer(&mut raft, 1, entries(3, (1, 1), &[2, 3], 0)),
        reply(3, true, 3)
    );
    assert_eq!(
        terms(&raft),
        [1, 2, 3],
        "the leftover of an old leader is replaced"
    );
    let Message::AppendReply {
        term: 3,
        success: false,
        ..
    } = answer(&mut raft, 2, entries(2, (0, 0), &[2], 1))
    else {
        panic!("a leader of an old term must be refused");
    };
    assert_eq!(terms(&raft), [1, 2, 3]);
}

#[test]
fn log_a_late_message_removes_nothing() {
    let mut raft = node(3, 1, &[]);
    raft.step(1, entries(1, (0, 0), &[1, 1, 1], 3));
    assert_eq!(
        answer(&mut raft, 1, entries(1, (0, 0), &[1], 0)),
        reply(1, true, 1),
        "this message confirms only entry 1"
    );
    assert_eq!(
        terms(&raft),
        [1, 1, 1],
        "an old message arrived late and removed committed entries"
    );
    assert_eq!(raft.commit(), 3, "the commit index never goes back");
}

#[test]
fn log_the_leader_goes_back_and_catches_up() {
    let mut raft = node(3, 3, &[1, 2, 3]);
    lead(&mut raft, &[1]);
    assert_eq!(
        answer(&mut raft, 2, reply(4, false, 1)),
        entries(4, (1, 1), &[2, 3, 4], 0),
        "everything behind the index in the answer"
    );
    raft.step(2, reply(4, true, 4));
    raft.take_messages();
    raft.step(2, reply(4, false, 0));
    raft.step(2, reply(4, true, 1));
    raft.take_messages();
    raft.propose(request(1, get("a")));
    let sent = raft.take_messages();
    let Some((_, Message::Append { prev_index, .. })) = sent.iter().find(|(to, _)| *to == 2) else {
        panic!("a new entry goes to everybody at once: {sent:?}");
    };
    assert_eq!(
        *prev_index, 4,
        "node 2 has confirmed 4 entries, and old answers don't change that"
    );
}

#[test]
fn log_only_the_leader_accepts_requests() {
    let mut raft = node(3, 0, &[]);
    assert_eq!(raft.propose(request(1, get("a"))), None);
    assert!(raft.disk().log.is_empty());
    lead(&mut raft, &[1]);
    assert_eq!(raft.propose(request(1, get("a"))), Some(2));
}

#[test]
fn commit_needs_a_majority() {
    let mut raft = node(5, 0, &[]);
    lead(&mut raft, &[1, 2]);
    raft.propose(request(1, get("a")));
    raft.step(1, reply(1, true, 2));
    raft.step(1, reply(1, true, 2));
    assert_eq!(raft.commit(), 0, "stored on 2 of 5 nodes");
    raft.step(2, reply(1, true, 1));
    assert_eq!(raft.commit(), 1, "entry 1 is on 3 nodes, entry 2 on 2");
    raft.step(4, reply(1, true, 2));
    assert_eq!(raft.commit(), 2);
}

#[test]
fn commit_no_entries_of_older_terms_alone() {
    let mut raft = node(5, 3, &[1, 2]);
    lead(&mut raft, &[1, 2]);
    raft.step(1, reply(4, true, 2));
    raft.step(2, reply(4, true, 2));
    assert_eq!(
        raft.commit(),
        0,
        "entry 2 is on a majority, but from term 2: a node with a log of term 3 could still win and replace it"
    );
    raft.step(1, reply(4, true, 3));
    raft.step(2, reply(4, true, 3));
    assert_eq!(
        raft.commit(),
        3,
        "with an entry of its own term everything before it is safe as well"
    );
}

#[test]
fn commit_of_a_follower_stops_at_confirmed_entries() {
    let mut raft = node(3, 2, &[1, 1, 1]);
    raft.step(1, entries(2, (1, 1), &[], 3));
    assert_eq!(
        raft.commit(),
        1,
        "the leader has only checked entry 1. Ours at 2 and 3 may be different from the committed ones"
    );
}

// ---------- The whole cluster ----------

#[test]
fn sim_stores_and_reads() {
    let mut c = Cluster::new(3, 1);
    assert_eq!(c.ask(1, put("city", "Oslo")), some("Oslo"));
    assert_eq!(
        c.ask(2, get("city")),
        some("Oslo"),
        "another client sees it"
    );
    assert_eq!(c.ask(2, get("moon")), None);
}

#[test]
fn sim_one_leader_is_enough() {
    for seed in 0..20 {
        let mut c = Cluster::new(5, seed);
        let leader = c.elect();
        let term = c.raft(leader).term();
        c.run(500);
        assert_eq!(
            (c.leader(), c.raft(leader).term()),
            (Some(leader), term),
            "seed {seed}: without failures there is no reason for a new election"
        );
    }
}

#[test]
fn sim_a_dead_leader_is_replaced_and_catches_up_later() {
    let mut c = Cluster::new(3, 2);
    c.ask(1, append("log", "a"));
    let old = c.elect();
    c.crash(old);
    assert_eq!(
        c.ask(1, append("log", "b")),
        some("ab"),
        "two of three servers are a majority"
    );
    c.start(old);
    c.run(100);
    let commit = c.committed() as u64;
    assert!(
        (0..3).all(|id| c.raft(id).commit() == commit),
        "all servers must have everything after a while"
    );
}

#[test]
fn sim_without_a_majority_nothing_is_committed() {
    let mut c = Cluster::new(5, 3);
    c.ask(1, put("a", "1"));
    let leader = c.elect();
    let friend = (leader + 1) % 5;
    c.split(&[leader, friend]);
    let before = c.raft(leader).commit();
    c.send(1, put("a", "2"));
    c.run(400);
    assert_eq!(
        c.raft(leader).commit(),
        before,
        "the leader has only one follower left and must not commit"
    );
    assert!(
        !c.is_waiting(1),
        "but the other three servers have a new leader and go on"
    );
    c.heal();
    assert_eq!(c.ask(2, get("a")), some("2"));
    c.run(100);
    assert_eq!(
        c.raft(leader).commit(),
        c.committed() as u64,
        "after the repair the old leader follows the new one"
    );
}

#[test]
fn sim_everything_restarts() {
    let mut c = Cluster::new(3, 4);
    c.ask(1, put("a", "1"));
    (0..3).for_each(|id| c.crash(id));
    c.run(10);
    (0..3).for_each(|id| c.start(id));
    assert_eq!(
        c.ask(1, get("a")),
        some("1"),
        "a power failure must not lose an answered write"
    );
}

/// Three clients append their own numbers to one text, while servers crash,
/// the network breaks, and messages get lost, doubled and delayed.
#[test]
fn sim_chaos_loses_and_doubles_nothing() {
    for seed in 0..25 {
        let mut c = Cluster::new(5, seed);
        let mut rng = StdRng::seed_from_u64(seed + 1000);
        (c.loss, c.doubles) = (10, 10);
        let mut sent = [0; 3];
        for _ in 0..150 {
            for client in 0..3 {
                if !c.is_waiting(client) && sent[client as usize] < 20 {
                    sent[client as usize] += 1;
                    c.send(
                        client,
                        append("log", &format!("{client}:{} ", sent[client as usize])),
                    );
                }
            }
            match rng.random_range(0..12) {
                0 => c.split(&[rng.random_range(0..5), rng.random_range(0..5)]),
                1 | 2 => c.heal(),
                3 => c.crash(rng.random_range(0..5)),
                4 => {
                    if let Some(leader) = c.leader() {
                        c.crash(leader);
                    }
                }
                5..=7 => (0..5).for_each(|id| c.start(id)),
                _ => {}
            }
            c.run(rng.random_range(5..40));
        }
        c.heal();
        (0..5).for_each(|id| c.start(id));
        (c.loss, c.doubles) = (0, 0);
        let text = c.ask(99, get("log")).unwrap_or_default();
        c.run(300);
        assert!(
            (0..3).all(|client| !c.is_waiting(client)),
            "seed {seed}: with a good network every request gets an answer"
        );
        let text = c.ask(99, get("log")).unwrap_or(text);
        for client in 0..3 {
            let mine: Vec<&str> = text
                .split(' ')
                .filter(|t| t.starts_with(&format!("{client}:")))
                .collect();
            let want: Vec<String> = (1..=sent[client as usize])
                .map(|n| format!("{client}:{n}"))
                .collect();
            assert_eq!(
                mine, want,
                "seed {seed}: each request of client {client} once and in order"
            );
        }
        assert!(
            sent.iter().sum::<u64>() > 20,
            "seed {seed}: hardly anything was done: {sent:?}"
        );
    }
}
