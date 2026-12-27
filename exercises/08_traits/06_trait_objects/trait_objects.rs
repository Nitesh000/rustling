// trait_objects: Different types in one list
//
// All elements of a `Vec` have the same type and the same size. But sometimes
// you want "anything that has this trait", in one list:
//
//     let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
//     for animal in &zoo { animal.speak(); }
//
// `dyn Speak` means: some type with the trait `Speak`, known only when the
// program runs. Its size is unknown too, so it has to live behind a pointer.
// `Box` is a pointer to a value on the heap that it owns.
//
// `Pipeline` cleans up text in several steps, which are chosen while the
// program runs.
//
// YOUR TASK: make it compile, then write `run`.
//
// Check it:  cargo run -- check trait_objects
// Stuck?     cargo run -- hint trait_objects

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

pub struct Pipeline {
    steps: Vec<Step>,
}

impl Pipeline {
    pub fn new(steps: Vec<Step>) -> Pipeline {
        Pipeline { steps }
    }

    /// Sends the text through all steps. Every step gets the result of the
    /// step before it.
    pub fn run(&self, text: &str) -> String {
        todo!("send {text:?} through {} steps", self.steps.len())
    }

    /// Returns the step with this name.
    pub fn find(&self, name: &str) -> Option<&Step> {
        for step in &self.steps {
            if step.name() == name {
                return Some(step.as_ref());
            }
        }
        None
    }
}
