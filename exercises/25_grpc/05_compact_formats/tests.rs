use compact_formats::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Point {
    x: u32,
    y: u32,
}

/// The number of bytes as postcard.
fn size<T: Serialize>(value: T) -> usize {
    postcard::to_stdvec(&value).unwrap().len()
}

#[track_caller]
fn check<T: PartialEq + std::fmt::Debug>(what: &str, guess: T, real: T) {
    assert!(guess == real, "{what}: you said {guess:?}, but look again at the rules");
}

#[test]
fn a_point() {
    check("JSON_POINT", JSON_POINT, serde_json::to_vec(&Point { x: 1, y: 2 }).unwrap().len());
    check("POSTCARD_POINT", POSTCARD_POINT, size(Point { x: 1, y: 2 }));
}

#[test]
fn numbers() {
    check("SMALL_NUMBER", SMALL_NUMBER, size(300_u64));
    check("BIGGEST_U32", BIGGEST_U32, size(u32::MAX));
    check("MINUS_ONE", MINUS_ONE, size(-1_i64));
}

#[test]
fn many_values() {
    check("TEXT", TEXT, size("héllo"));
    check("LIST", LIST, size(vec![1_u32, 2, 3]));
    check("ARRAY", ARRAY, size([1_u32, 2, 3]));
    check("HALF", HALF, size(Some(0.5_f64)));
}

#[derive(Serialize, Deserialize)]
struct Order {
    id: u32,
    count: u32,
}

#[derive(Deserialize)]
struct Swapped {
    count: u32,
    id: u32,
}

#[derive(Deserialize)]
struct Added {
    id: u32,
    count: u32,
    #[serde(default)]
    note: String,
}

fn outcome<T, E>(read: Result<T, E>, id_and_count: impl Fn(&T) -> (u32, u32)) -> Outcome {
    match read {
        Err(_) => Outcome::Error,
        Ok(order) if id_and_count(&order) == (7, 2) => Outcome::Right,
        Ok(_) => Outcome::Wrong,
    }
}

fn from_json<T: DeserializeOwned>() -> serde_json::Result<T> {
    serde_json::from_str(&serde_json::to_string(&Order { id: 7, count: 2 }).unwrap())
}

fn from_postcard<T: DeserializeOwned>() -> postcard::Result<T> {
    postcard::from_bytes(&postcard::to_stdvec(&Order { id: 7, count: 2 }).unwrap())
}

#[test]
fn a_new_order_of_the_fields() {
    check(
        "JSON_FIELDS_SWAPPED",
        JSON_FIELDS_SWAPPED,
        outcome(from_json(), |o: &Swapped| (o.id, o.count)),
    );
    check(
        "POSTCARD_FIELDS_SWAPPED",
        POSTCARD_FIELDS_SWAPPED,
        outcome(from_postcard(), |o: &Swapped| (o.id, o.count)),
    );
}

#[test]
fn a_new_field_at_the_end() {
    let read = |o: &Added| {
        assert_eq!(o.note, "");
        (o.id, o.count)
    };
    check("JSON_FIELD_ADDED", JSON_FIELD_ADDED, outcome(from_json(), read));
    check("POSTCARD_FIELD_ADDED", POSTCARD_FIELD_ADDED, outcome(from_postcard(), read));
}
