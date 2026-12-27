//! Reads a Dockerfile for the tests. You don't need to change this.

/// One instruction, for example `RUN` and "cargo build".
#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub args: String,
}

/// Everything from one FROM to the next.
#[derive(Clone, Debug)]
pub struct Stage {
    /// The text after FROM
    pub image: String,
    pub steps: Vec<Step>,
}

impl Stage {
    /// The arguments of all instructions with this name.
    pub fn all(&self, name: &str) -> Vec<&str> {
        self.steps.iter().filter(|s| s.name == name).map(|s| s.args.as_str()).collect()
    }
}

pub fn parse(text: &str) -> Vec<Stage> {
    let lines: Vec<&str> =
        text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    // A backslash at the end of a line continues it.
    let joined = lines.join("\n").replace("\\\n", " ");
    let mut stages: Vec<Stage> = vec![];
    for line in joined.lines() {
        let (name, args) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let step = Step {
            name: name.to_uppercase(),
            args: args.split_whitespace().collect::<Vec<_>>().join(" "),
        };
        if step.name == "FROM" {
            stages.push(Stage { image: step.args, steps: vec![] });
        } else if let Some(stage) = stages.last_mut() {
            stage.steps.push(step);
        }
    }
    stages
}
