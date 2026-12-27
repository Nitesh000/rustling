// ownership_quiz: Think like the compiler (one possible solution)

// Numbers are copied, so both variables have their own 5.
pub const PIECE_1: &str = "ok";

// The compiler doesn't use the value of `hungry`. On one of the two ways the soup
// is eaten, so afterwards nobody can be sure that it is still there. (E0382)
pub const PIECE_2: &str = "moved";

// The soup was moved, but then `lunch` got a new value. A `mut` variable can be
// filled again after a move.
pub const PIECE_3: &str = "ok";

// Two readers are fine. Both borrows end at the `println!`, because nobody uses
// them later. So the text may change after that line.
pub const PIECE_4: &str = "ok";

// `start` is used after the change. A longer text may need a new place in memory,
// and `start` would still point to the old one. (E0502)
pub const PIECE_5: &str = "borrowed";

// `lunch` is freed at the closing brace, and `menu` would point to nothing. (E0597)
pub const PIECE_6: &str = "too short";

// The text moves out of the block, to an owner who lives longer.
pub const PIECE_7: &str = "ok";

// `eat` would free the soup while `view` still points to it. (E0505)
pub const PIECE_8: &str = "borrowed";
