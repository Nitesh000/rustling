use trait_objects::{Pipeline, Replace, Step, Trim};

fn replace(from: &str, to: &str) -> Box<Replace> {
    Box::new(Replace { from: from.to_string(), to: to.to_string() })
}

/// A step that trait_objects.rs doesn't know.
struct Shout;

impl Step for Shout {
    fn name(&self) -> String {
        "shout".to_string()
    }
    fn apply(&self, text: &str) -> String {
        text.to_uppercase()
    }
}

#[test]
fn one_pipeline_mixes_different_types() {
    let pipeline = Pipeline::new(vec![Box::new(Trim), replace("cat", "dog"), Box::new(Shout)]);
    assert_eq!(pipeline.run("  my cat  "), "MY DOG");
}

#[test]
fn every_step_gets_the_result_of_the_one_before() {
    let there_and_back = Pipeline::new(vec![replace("a", "b"), replace("b", "c")]);
    assert_eq!(there_and_back.run("ab"), "cc", "a becomes b, and then every b becomes c");
    let other_order = Pipeline::new(vec![replace("b", "c"), replace("a", "b")]);
    assert_eq!(other_order.run("ab"), "bc", "the order of the steps matters");
}

#[test]
fn a_pipeline_without_steps_changes_nothing() {
    assert_eq!(Pipeline::new(vec![]).run(" as it was "), " as it was ");
}

#[test]
fn find_returns_a_step_that_can_be_used() {
    let pipeline = Pipeline::new(vec![Box::new(Trim), replace("x", "y")]);
    let step = pipeline.find("replace x with y").expect("this step is in the pipeline");
    assert_eq!(step.apply("xx"), "yy");
    assert!(pipeline.find("shout").is_none());
}
