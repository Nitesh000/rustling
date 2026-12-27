// protobuf_messages: Numbers instead of names (one possible solution)

use prost::{DecodeError, Message};

#[derive(Clone, PartialEq, Message)]
pub struct Reading {
    #[prost(string, tag = "1")]
    pub sensor: String,
    // Without `optional`, proto3 doesn't send a 0 at all, and "0 percent" looks
    // the same as "not measured". With it, prost uses an `Option`.
    #[prost(uint32, optional, tag = "2")]
    pub humidity: Option<u32>,
    // Both int32 and sint32 are an `i32` in Rust, but their bytes differ. sint32
    // makes small negative numbers small. As int32, each needs ten bytes.
    #[prost(sint32, tag = "3")]
    pub celsius: i32,
    #[prost(uint32, repeated, tag = "4")]
    pub errors: Vec<u32>,
}

pub fn encode(sensor: &str, celsius: i32, humidity: Option<u32>, errors: &[u32]) -> Vec<u8> {
    Reading { sensor: sensor.into(), celsius, humidity, errors: errors.to_vec() }.encode_to_vec()
}

/// For example "roof: -5 C, humidity 40 %, 2 errors".
pub fn describe(bytes: &[u8]) -> Result<String, DecodeError> {
    let r = Reading::decode(bytes)?;
    let humidity = r.humidity.map_or("unknown".to_string(), |h| format!("{h} %"));
    Ok(format!("{}: {} C, humidity {humidity}, {} errors", r.sensor, r.celsius, r.errors.len()))
}
