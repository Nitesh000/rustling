// shape_registry: A drawing program with plug-ins (project)
//
// The program knows circles and rectangles. Other people want to add their own
// shapes, without changing this file. So we need a register: a map from the
// name of a shape to a function that builds it.
//
//     let mut registry = Registry::new();
//     registry.register("circle", build_circle);
//     let shape = registry.build("circle 2")?;     // Box<dyn Shape>
//     shape.area()                                 // 12.566...
//
// Web servers find the code for a page in the same way, and so do database
// drivers and games.
//
// YOUR TASK: complete everything that says TODO.
//
// Check it:  cargo run -- check shape_registry
// Stuck?     cargo run -- hint shape_registry

use std::collections::BTreeMap;
use std::fmt;

pub trait Shape: fmt::Debug {
    fn area(&self) -> f64;

    /// How many square meters of paint are needed for `coats` layers.
    fn paint(&self, coats: u32) -> f64 {
        self.area() * f64::from(coats)
    }
}

/// A function that builds a shape from the numbers behind its name.
pub type Builder = fn(&[f64]) -> Result<Box<dyn Shape>, ShapeError>;

#[derive(Debug, Clone, PartialEq)]
pub enum ShapeError {
    /// The line is empty, or has only spaces.
    Empty,
    /// Nobody has registered this name.
    UnknownShape(String),
    /// This text is not a number.
    NotANumber(String),
    /// The shape needs another number of values.
    WrongCount { expected: usize, found: usize },
    /// A length must be greater than 0, and not infinite.
    BadLength(f64),
}

// TODO: people should see these messages. Implement `Display`, and also
// `std::error::Error`, so that `?` works in functions that return `Box<dyn Error>`:
//   Empty          "the line is empty"
//   UnknownShape   "unknown shape: blob"
//   NotANumber     "not a number: two"
//   WrongCount     "expected 2 values, found 1"
//   BadLength      "bad length: -1"

#[derive(Debug)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

// TODO: implement `Shape` for both.

/// Checks that there are exactly `expected` values, and that all of them are
/// good lengths. The number of values is checked first.
pub fn check_lengths(values: &[f64], expected: usize) -> Result<(), ShapeError> {
    todo!("check that {values:?} are {expected} good lengths")
}

/// One value: the radius.
pub fn build_circle(values: &[f64]) -> Result<Box<dyn Shape>, ShapeError> {
    todo!("a circle from {values:?}")
}

/// Two values: width and height.
pub fn build_rectangle(values: &[f64]) -> Result<Box<dyn Shape>, ShapeError> {
    todo!("a rectangle from {values:?}")
}

#[derive(Default)]
pub struct Registry {
    builders: BTreeMap<String, Builder>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    /// Adds a kind of shape. A second builder for the same name replaces the first.
    pub fn register(&mut self, name: &str, builder: Builder) {
        self.builders.insert(name.to_string(), builder);
    }

    /// Builds a shape from a line like "rectangle 2 3.5".
    pub fn build(&self, line: &str) -> Result<Box<dyn Shape>, ShapeError> {
        todo!("build {line:?} with one of {} builders", self.builders.len())
    }

    /// Builds one shape per line and skips empty lines. Stops at the first error.
    pub fn build_all(&self, text: &str) -> Result<Vec<Box<dyn Shape>>, ShapeError> {
        todo!("build every line of {text:?}")
    }
}

/// The area of all shapes together.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!("add up {} areas", shapes.len())
}
