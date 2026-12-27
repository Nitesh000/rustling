// quorums: How many copies are enough?
//
// A database keeps N copies of every value on N nodes. A write is done when W
// nodes have confirmed it. A read asks R nodes and takes the newest version
// that it gets. Which nodes answer is a matter of luck: some are slow, some are
// down.
//
// If the W nodes and the R nodes always have at least one node in common, a
// read always sees the newest finished write. Many databases let you choose the
// numbers: small ones are fast, big ones are safe.
//
// YOUR TASK: answer the questions with pen and paper. Replace every `None` with
// `Some(...)`. The tests try all combinations of nodes and compare.
//
// Check it:  cargo run -- check quorums
// Stuck?     cargo run -- hint quorums

/// N = 3, W = 2, R = 2. Does every read see the newest finished write?
pub const FRESH_3_2_2: Option<bool> = None;

/// N = 3, W = 1, R = 1. The fastest setting. The same question.
pub const FRESH_3_1_1: Option<bool> = None;

/// N = 5, W = 3, R = 2. The same question.
pub const FRESH_5_3_2: Option<bool> = None;

/// N = 3, W = 3, R = 1. The same question.
pub const FRESH_3_3_1: Option<bool> = None;

/// N = 3, W = 3, R = 1. How many nodes may be down so that writes still work?
pub const DOWN_FOR_WRITES_3_3: Option<usize> = None;

/// With majorities for W and R: how many of 5 nodes may be down so that reads
/// and writes still work?
pub const DOWN_MAJORITY_5: Option<usize> = None;

/// And how many of 6 nodes?
pub const DOWN_MAJORITY_6: Option<usize> = None;

/// N = 5. The network breaks into a group of 3 and a group of 2 nodes, and
/// each group has clients. With W = 3: can both groups finish writes, so that
/// the data goes apart?
pub const SPLIT_BRAIN_W3: Option<bool> = None;

/// The same broken network with W = 2.
pub const SPLIT_BRAIN_W2: Option<bool> = None;

/// N = 3, W = 2, R = 2. A write reaches only one node, then the network fails.
/// The client gets the answer "write failed". Can a later read return this
/// value anyway?
pub const FAILED_WRITE_CAN_APPEAR: Option<bool> = None;

/// The same situation. After one read has returned this value: does every
/// following read return it as well, if reads change nothing?
pub const APPEARED_WRITE_STAYS: Option<bool> = None;
