// protobuf_messages: Numbers instead of names
//
// Protocol Buffers ("protobuf") describe messages in a small language of their
// own. All sides, in whatever language, follow this description:
//
//     syntax = "proto3";
//     message Reading {
//       string sensor = 1;             // the numbers are part of the format
//       optional uint32 humidity = 2;  // percent. Some sensors don't measure it.
//       sint32 celsius = 3;
//       repeated uint32 errors = 4;
//     }
//
// JSON sends the names with every message. Protobuf sends only the numbers
// ("tags"), so it is small, and nobody notices when the two sides disagree
// about a number or a type: the values are just wrong, or missing.
//
// In Rust the crate `prost` does the work. Usually it writes the structs for
// you from the .proto file. Here you see what is inside.
//
// YOUR TASK: somebody typed the struct below by hand from the description
// above. It works fine with itself, but not with the sensors, which are written
// in C. Compare it carefully with the description and repair it. Then make
// `describe` say "humidity unknown" if a sensor sent none, and `encode` leave
// the humidity out for `None`.
//
// Check it:  cargo run -- check protobuf_messages
// Stuck?     cargo run -- hint protobuf_messages

use prost::{DecodeError, Message};

#[derive(Clone, PartialEq, Message)]
pub struct Reading {
    #[prost(string, tag = "1")]
    pub sensor: String,
    #[prost(int32, tag = "2")]
    pub celsius: i32,
    #[prost(uint32, tag = "3")]
    pub humidity: u32,
    #[prost(uint32, repeated, tag = "4")]
    pub errors: Vec<u32>,
}

pub fn encode(sensor: &str, celsius: i32, humidity: Option<u32>, errors: &[u32]) -> Vec<u8> {
    let humidity = humidity.unwrap_or_default();
    Reading { sensor: sensor.into(), celsius, humidity, errors: errors.to_vec() }.encode_to_vec()
}

/// For example "roof: -5 C, humidity 40 %, 2 errors".
pub fn describe(bytes: &[u8]) -> Result<String, DecodeError> {
    let r = Reading::decode(bytes)?;
    Ok(format!(
        "{}: {} C, humidity {} %, {} errors",
        r.sensor,
        r.celsius,
        r.humidity,
        r.errors.len()
    ))
}
