use serde_basics::{Parcel, parse, to_json};

fn parcel() -> Parcel {
    Parcel { tracking_id: "PX-1".into(), weight_grams: 1200, express: true, delivery_note: None }
}

#[test]
fn reads_what_the_service_sends() {
    let got = parse(r#"{"trackingId": "PX-1", "weightGrams": 1200, "express": true}"#);
    assert_eq!(got.expect("this is the example from the task"), parcel());
}

#[test]
fn reads_the_optional_note() {
    let got = parse(r#"{"trackingId": "PX-1", "weightGrams": 1200, "express": true, "deliveryNote": "ring twice"}"#);
    assert_eq!(got.unwrap().delivery_note.as_deref(), Some("ring twice"));
    let got = parse(r#"{"trackingId": "PX-1", "weightGrams": 1200, "express": true, "deliveryNote": null}"#);
    assert_eq!(got.unwrap().delivery_note, None, "null means that there is no note");
}

#[test]
fn writes_the_same_names() {
    let json = to_json(&parcel()).unwrap();
    assert_eq!(
        json, r#"{"trackingId":"PX-1","weightGrams":1200,"express":true}"#,
        "camelCase names, and no \"deliveryNote\":null"
    );
}

#[test]
fn writes_a_note_if_there_is_one() {
    let p = Parcel { delivery_note: Some("ring twice".into()), ..parcel() };
    let json = to_json(&p).unwrap();
    assert!(json.contains(r#""deliveryNote":"ring twice""#), "{json}");
    assert_eq!(parse(&json).unwrap(), p, "reading what we wrote gives the same parcel");
}

#[test]
fn other_missing_fields_are_errors() {
    let err = parse(r#"{"trackingId": "PX-1", "express": true}"#).expect_err("the weight is missing");
    assert!(err.to_string().contains("missing field `weightGrams`"), "{err}");
}

#[test]
fn unknown_names_are_errors() {
    let err = parse(r#"{"trackingId": "PX-1", "weightGrams": 1, "express": true, "delivreyNote": "x"}"#)
        .expect_err("there is a typo in delivreyNote");
    assert!(err.to_string().contains("unknown field `delivreyNote`"), "{err}");
}

#[test]
fn wrong_types_are_errors() {
    assert!(parse(r#"{"trackingId": "PX-1", "weightGrams": -5, "express": true}"#).is_err(), "a negative weight");
    assert!(parse(r#"{"trackingId": "PX-1", "weightGrams": "5", "express": true}"#).is_err(), "a string isn't a number");
}
