// structs: A parcel with a name on it
//
// A struct keeps values together that belong together. Every field has a name:
//
//     struct Point { x: i32, y: i32 }
//
//     let p = Point { x: 1, y: 2 };    // every field needs a value
//     let q = Point { x: 5, ..p };     // the other fields come from p
//     println!("{}", q.y);             // 2
//
// `..p` takes the remaining fields out of `p`. Text in a `String` field moves,
// as it does everywhere else in Rust.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check structs
// Stuck?     cargo run -- hint structs

/// `derive` lets tests compare parcels (`==`) and print them (`{:?}`).
#[derive(Debug, PartialEq)]
pub struct Parcel {
    pub recipient: String,
    pub weight_grams: u32,
    pub express: bool,
}

/// A new parcel. It is not express.
pub fn new_parcel(recipient: &str, weight_grams: u32) -> Parcel {
    // TODO
    todo!("pack {weight_grams} g for {recipient}")
}

/// The same parcel, but express.
pub fn upgrade(parcel: Parcel) -> Parcel {
    // TODO: this gives back the parcel as it was.
    parcel
}

/// A new parcel for somebody else with the same weight and speed. The
/// original stays as it is, because we only borrow it.
pub fn copy_for(parcel: &Parcel, recipient: &str) -> Parcel {
    // TODO
    todo!("copy {parcel:?} for {recipient}")
}
