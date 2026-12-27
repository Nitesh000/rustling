// structs: A parcel with a name on it (one possible solution)

/// `derive` lets tests compare parcels (`==`) and print them (`{:?}`).
#[derive(Debug, PartialEq)]
pub struct Parcel {
    pub recipient: String,
    pub weight_grams: u32,
    pub express: bool,
}

/// A new parcel. It is not express.
pub fn new_parcel(recipient: &str, weight_grams: u32) -> Parcel {
    Parcel {
        recipient: recipient.to_string(),
        // The variable has the same name as the field, so once is enough.
        weight_grams,
        express: false,
    }
}

/// The same parcel, but express.
pub fn upgrade(parcel: Parcel) -> Parcel {
    // We own `parcel`, so its String can move into the new one. No copy needed.
    Parcel { express: true, ..parcel }
}

/// A new parcel for somebody else with the same weight and speed. The
/// original stays as it is, because we only borrow it.
pub fn copy_for(parcel: &Parcel, recipient: &str) -> Parcel {
    // `..*parcel` only takes the fields that we don't set ourselves. Those are
    // a number and a bool, which are copied, so borrowing is enough.
    Parcel { recipient: recipient.to_string(), ..*parcel }
}
