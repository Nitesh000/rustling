//! Helpers for the tests. You don't need to change this.

pub use serde_yaml_ng::Value;

pub fn parse(text: &str) -> Value {
    serde_yaml_ng::from_str(text).unwrap_or_else(|e| panic!("ci.yml is not valid YAML: {e}"))
}

/// All `run` commands of a job in one text.
pub fn commands(job: &Value) -> String {
    let steps = job["steps"].as_sequence().into_iter().flatten();
    steps.filter_map(|s| s["run"].as_str()).collect::<Vec<_>>().join("\n")
}

/// All jobs with their names.
pub fn jobs(ci: &Value) -> Vec<(String, Value)> {
    let jobs = ci["jobs"].as_mapping().into_iter().flatten();
    jobs.map(|(k, v)| (k.as_str().unwrap_or_default().to_string(), v.clone())).collect()
}
