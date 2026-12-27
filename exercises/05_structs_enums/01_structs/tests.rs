use structs::{Parcel, copy_for, new_parcel, upgrade};

fn parcel(recipient: &str, weight_grams: u32, express: bool) -> Parcel {
    Parcel { recipient: recipient.to_string(), weight_grams, express }
}

#[test]
fn a_new_parcel_is_not_express() {
    assert_eq!(new_parcel("Amina", 750), parcel("Amina", 750, false));
}

#[test]
fn upgrade_changes_only_the_speed() {
    assert_eq!(upgrade(parcel("Amina", 750, false)), parcel("Amina", 750, true));
}

#[test]
fn upgrading_twice_is_still_express() {
    assert_eq!(
        upgrade(parcel("Bo", 20, true)),
        parcel("Bo", 20, true),
        "upgrade makes a parcel express, it doesn't switch express on and off"
    );
}

#[test]
fn copy_for_keeps_weight_and_speed() {
    let original = parcel("Amina", 1200, true);
    assert_eq!(copy_for(&original, "Chen"), parcel("Chen", 1200, true));
    assert_eq!(original, parcel("Amina", 1200, true), "the original must stay as it was");
}
