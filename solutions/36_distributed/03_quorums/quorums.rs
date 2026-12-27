// quorums: How many copies are enough? (one possible solution)

/// N = 3, W = 2, R = 2. Does every read see the newest finished write?
// Any 2 and any other 2 of 3 nodes share one: 2 + 2 > 3.
pub const FRESH_3_2_2: Option<bool> = Some(true);

/// N = 3, W = 1, R = 1. The fastest setting. The same question.
// The read may ask one of the two nodes that don't have the value yet.
pub const FRESH_3_1_1: Option<bool> = Some(false);

/// N = 5, W = 3, R = 2. The same question.
// 3 + 2 is exactly 5, so the groups can miss each other. It must be more.
pub const FRESH_5_3_2: Option<bool> = Some(false);

/// N = 3, W = 3, R = 1. The same question.
pub const FRESH_3_3_1: Option<bool> = Some(true);

/// N = 3, W = 3, R = 1. How many nodes may be down so that writes still work?
// The price of cheap reads: one lost node stops all writes.
pub const DOWN_FOR_WRITES_3_3: Option<usize> = Some(0);

/// With majorities for W and R: how many of 5 nodes may be down so that reads
/// and writes still work?
pub const DOWN_MAJORITY_5: Option<usize> = Some(2);

/// And how many of 6 nodes?
// A majority of 6 is 4. The sixth node costs money and gives no extra safety,
// which is why clusters have 3, 5 or 7 nodes.
pub const DOWN_MAJORITY_6: Option<usize> = Some(2);

/// N = 5. The network breaks into a group of 3 and a group of 2 nodes, and
/// each group has clients. With W = 3: can both groups finish writes, so that
/// the data goes apart?
pub const SPLIT_BRAIN_W3: Option<bool> = Some(false);

/// The same broken network with W = 2.
pub const SPLIT_BRAIN_W2: Option<bool> = Some(true);

/// N = 3, W = 2, R = 2. A write reaches only one node, then the network fails.
/// The client gets the answer "write failed". Can a later read return this
/// value anyway?
// "Failed" means "not confirmed", and not "did not happen". So the client must
// be able to repeat the write safely.
pub const FAILED_WRITE_CAN_APPEAR: Option<bool> = Some(true);

/// The same situation. After one read has returned this value: does every
/// following read return it as well, if reads change nothing?
// The next read may ask the two other nodes, and the value is gone again. So
// good databases repair: the reader writes the newest version back.
pub const APPEARED_WRITE_STAYS: Option<bool> = Some(false);
