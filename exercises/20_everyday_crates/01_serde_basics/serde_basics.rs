// serde_basics: From JSON to structs
//
// `serde` turns Rust values into data formats and back. You describe the data
// once with a derive, and crates like `serde_json` or `toml` do the rest:
//
//     #[derive(Serialize, Deserialize)]
//     struct Point { x: i32, y: i32 }
//
//     let p: Point = serde_json::from_str(r#"{"x": 1, "y": 2}"#)?;
//     let text = serde_json::to_string(&p)?;
//
// Attributes adapt the names and rules, for example
// `#[serde(rename_all = "kebab-case")]` above a struct.
//
// YOUR TASK: a parcel service sends us this:
//
//     {"trackingId": "PX-1", "weightGrams": 1200, "express": true}
//
// 1. Make the code compile.
// 2. Read and write the service's names. The Rust names stay as they are.
// 3. Some parcels have a "deliveryNote". Most don't, and then the JSON that we
//    write must not mention it either.
// 4. A name that we don't know must be an error, because a typo in our own
//    test data once went unnoticed for months.
//
// Check it:  cargo run -- check serde_basics
// Stuck?     cargo run -- hint serde_basics

#[derive(Debug, Clone, PartialEq)]
pub struct Parcel {
    pub tracking_id: String,
    pub weight_grams: u32,
    pub express: bool,
    pub delivery_note: Option<String>,
}

pub fn parse(json: &str) -> Result<Parcel, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn to_json(parcel: &Parcel) -> Result<String, serde_json::Error> {
    serde_json::to_string(parcel)
}
