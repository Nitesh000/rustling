// modules: One crate, many files
//
// Rust doesn't look for files by itself. A file belongs to your program only
// when its parent says so with `mod`:
//
//     mod kitchen;        // in the main file: loads kitchen.rs
//     mod oven;           // in kitchen.rs:    loads kitchen/oven.rs
//
// `use` is different. It loads nothing. It only gives a short name to something
// that is already in the program. Paths can start in three places:
//
//     crate::menu::Dish   // from the top of this crate
//     super::Dish         // from the parent module
//     self::Dish          // from this module
//
// The files of this exercise:
//
//     modules.rs              the top of the crate
//     menu.rs                 finished, please leave it alone
//     order.rs
//     order/discount.rs
//
// YOUR TASK: connect the files, so that the crate compiles. The functions
// themselves are fine. Edit modules.rs, order.rs and order/discount.rs.
//
// Check it:  cargo run -- check modules
// Stuck?     cargo run -- hint modules

pub mod menu;
