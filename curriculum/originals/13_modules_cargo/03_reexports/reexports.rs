// reexports: A tidy front door
//
// The modules of a crate are arranged for its authors. Users want short paths
// that never change. `pub use` gives an item a second, public address:
//
//     mod engine { pub mod v2 { pub struct Motor; } }
//     pub use engine::v2::Motor;      // users write my_crate::Motor
//
// Now you can move `Motor` to another file and nobody notices.
//
// Two customs you'll see in many crates:
//   - A `prelude` module with the things that almost every user needs, made for
//     `use my_crate::prelude::*;`. Traits often go in there, because their
//     methods only work when the trait is in scope.
//   - If your functions take or return types of another crate, `pub use` that
//     crate. Then users can be sure to have the very same version of it.
//
// YOUR TASK: the modules below are complete. Add the re-exports that make these
// lines work for users, without making any of the three modules public:
//
//     use reexports::{Client, Error};
//     use reexports::prelude::*;             // Client and the trait SendExt
//     use reexports::serde_json::json;
//
// Check it:  cargo run -- check reexports
// Stuck?     cargo run -- hint reexports

mod client;
mod ext;
mod types;

// TODO: the front door
