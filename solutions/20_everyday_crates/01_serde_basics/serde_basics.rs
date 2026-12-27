// serde_basics: From JSON to structs (one possible solution)

use serde::{Deserialize, Serialize};

// `deny_unknown_fields` finds typos, but it also means that the service can't
// add a field without breaking us. Use it for data that you control, such as
// configuration, and think twice for the data of others.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Parcel {
    pub tracking_id: String,
    pub weight_grams: u32,
    pub express: bool,
    // Reading: a missing Option is already None. Only writing needs a rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_note: Option<String>,
}

pub fn parse(json: &str) -> Result<Parcel, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn to_json(parcel: &Parcel) -> Result<String, serde_json::Error> {
    serde_json::to_string(parcel)
}
