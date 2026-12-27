//! Helpers for the tests. You don't need to change this.

use serde::Deserialize;
pub use serde_yaml_ng::Value;

/// The part of a YAML file with this `kind`. `---` separates the parts.
pub fn find(text: &str, kind: &str) -> Value {
    let parts = serde_yaml_ng::Deserializer::from_str(text).map(|part| {
        Value::deserialize(part).unwrap_or_else(|e| panic!("deploy.yaml is not valid YAML: {e}"))
    });
    parts
        .into_iter()
        .find(|p| p["kind"].as_str() == Some(kind))
        .unwrap_or_else(|| panic!("no `kind: {kind}`"))
}
