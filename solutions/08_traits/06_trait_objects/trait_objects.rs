// trait_objects: Different types in one list (one possible solution)

pub trait Step {
    fn name(&self) -> String;
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Step for Trim {
    fn name(&self) -> String {
        "trim".to_string()
    }
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Step for Replace {
    fn name(&self) -> String {
        format!("replace {} with {}", self.from, self.to)
    }
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

// An enum with one variant per step would work too, and it is a good choice if
// you know all variants. With `dyn Step`, others can add steps of their own.
pub struct Pipeline {
    steps: Vec<Box<dyn Step>>,
}

impl Pipeline {
    pub fn new(steps: Vec<Box<dyn Step>>) -> Pipeline {
        Pipeline { steps }
    }

    /// Sends the text through all steps. Every step gets the result of the
    /// step before it.
    pub fn run(&self, text: &str) -> String {
        let mut text = text.to_string();
        for step in &self.steps {
            text = step.apply(&text);
        }
        text
    }

    /// Returns the step with this name.
    // The caller only looks at the step, so a plain reference is enough. It is
    // a pointer too, so no Box is needed here.
    pub fn find(&self, name: &str) -> Option<&dyn Step> {
        for step in &self.steps {
            if step.name() == name {
                return Some(step.as_ref());
            }
        }
        None
    }
}
