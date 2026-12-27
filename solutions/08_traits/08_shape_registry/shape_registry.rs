// shape_registry: A drawing program with plug-ins (one possible solution)

use std::collections::BTreeMap;
use std::f64::consts::PI;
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

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShapeError::Empty => write!(f, "the line is empty"),
            ShapeError::UnknownShape(name) => write!(f, "unknown shape: {name}"),
            ShapeError::NotANumber(text) => write!(f, "not a number: {text}"),
            ShapeError::WrongCount { expected, found } => {
                write!(f, "expected {expected} values, found {found}")
            }
            ShapeError::BadLength(length) => write!(f, "bad length: {length}"),
        }
    }
}

// All methods of `Error` have defaults, so nothing is left to write.
impl std::error::Error for ShapeError {}

#[derive(Debug)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// Checks that there are exactly `expected` values, and that all of them are
/// good lengths. The number of values is checked first.
pub fn check_lengths(values: &[f64], expected: usize) -> Result<(), ShapeError> {
    if values.len() != expected {
        return Err(ShapeError::WrongCount { expected, found: values.len() });
    }
    for &value in values {
        // Asking "is it good?" also refuses NaN. Asking `value <= 0.0` would
        // let it pass, because every comparison with NaN is false.
        let good = value > 0.0 && value.is_finite();
        if !good {
            return Err(ShapeError::BadLength(value));
        }
    }
    Ok(())
}

/// One value: the radius.
pub fn build_circle(values: &[f64]) -> Result<Box<dyn Shape>, ShapeError> {
    check_lengths(values, 1)?;
    Ok(Box::new(Circle { radius: values[0] }))
}

/// Two values: width and height.
pub fn build_rectangle(values: &[f64]) -> Result<Box<dyn Shape>, ShapeError> {
    check_lengths(values, 2)?;
    Ok(Box::new(Rectangle { width: values[0], height: values[1] }))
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
        let mut words = line.split_whitespace();
        let Some(name) = words.next() else {
            return Err(ShapeError::Empty);
        };
        let Some(builder) = self.builders.get(name) else {
            return Err(ShapeError::UnknownShape(name.to_string()));
        };
        let mut values = Vec::new();
        for word in words {
            match word.parse() {
                Ok(value) => values.push(value),
                Err(_) => return Err(ShapeError::NotANumber(word.to_string())),
            }
        }
        // The registry knows nothing about circles. The builder does the rest.
        builder(&values)
    }

    /// Builds one shape per line and skips empty lines. Stops at the first error.
    pub fn build_all(&self, text: &str) -> Result<Vec<Box<dyn Shape>>, ShapeError> {
        let mut shapes = Vec::new();
        for line in text.lines() {
            if !line.trim().is_empty() {
                shapes.push(self.build(line)?);
            }
        }
        Ok(shapes)
    }
}

/// The area of all shapes together.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}
