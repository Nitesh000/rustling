use shape_registry::{Registry, Shape, ShapeError, build_circle, build_rectangle, check_lengths, total_area};
use std::error::Error;
use std::f64::consts::PI;

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.register("circle", build_circle);
    registry.register("rectangle", build_rectangle);
    registry
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "expected {b}, got {a}");
}

/// A plug-in from somebody else.
#[derive(Debug)]
struct Wall {
    length: f64,
}

impl Shape for Wall {
    fn area(&self) -> f64 {
        self.length * 2.5
    }
    fn paint(&self, coats: u32) -> f64 {
        self.area() * f64::from(coats) + 1.0
    }
}

fn build_wall(values: &[f64]) -> Result<Box<dyn Shape>, ShapeError> {
    check_lengths(values, 1)?;
    Ok(Box::new(Wall { length: values[0] }))
}

#[test]
fn builds_the_known_shapes() {
    assert_close(registry().build("circle 2").unwrap().area(), 4.0 * PI);
    assert_close(registry().build("  rectangle   2 3.5 ").unwrap().area(), 7.0);
    assert_close(registry().build("rectangle 2 3.5").unwrap().paint(2), 14.0);
}

#[test]
fn a_plug_in_works_like_the_built_in_shapes() {
    let mut registry = registry();
    registry.register("wall", build_wall);
    let wall = registry.build("wall 4").unwrap();
    assert_close(wall.area(), 10.0);
    assert_close(wall.paint(2), 21.0);
}

#[test]
fn the_last_registration_wins() {
    let mut registry = registry();
    registry.register("circle", build_wall);
    assert_close(registry.build("circle 4").unwrap().area(), 10.0);
}

#[test]
fn every_mistake_has_its_own_error() {
    let registry = registry();
    for (line, error) in [
        ("", ShapeError::Empty),
        ("   ", ShapeError::Empty),
        ("blob 1", ShapeError::UnknownShape("blob".to_string())),
        ("circle two", ShapeError::NotANumber("two".to_string())),
        ("circle", ShapeError::WrongCount { expected: 1, found: 0 }),
        ("rectangle 1", ShapeError::WrongCount { expected: 2, found: 1 }),
        ("rectangle 1 2 3", ShapeError::WrongCount { expected: 2, found: 3 }),
        ("rectangle 1 -1", ShapeError::BadLength(-1.0)),
        ("circle 0", ShapeError::BadLength(0.0)),
        ("circle inf", ShapeError::BadLength(f64::INFINITY)),
    ] {
        match registry.build(line) {
            Ok(shape) => panic!("{line:?} should be an error, but it built {shape:?}"),
            Err(found) => assert_eq!(found, error, "for the line {line:?}"),
        }
    }
}

#[test]
fn not_a_number_is_no_length() {
    // "NaN" is a valid f64, and every comparison with it is false.
    let result = registry().build("circle NaN");
    assert!(matches!(result, Err(ShapeError::BadLength(_))), "a circle with the radius NaN makes every total NaN: {result:?}");
}

#[test]
fn errors_have_messages_for_people() {
    assert_eq!(ShapeError::Empty.to_string(), "the line is empty");
    assert_eq!(ShapeError::UnknownShape("blob".to_string()).to_string(), "unknown shape: blob");
    assert_eq!(ShapeError::NotANumber("two".to_string()).to_string(), "not a number: two");
    assert_eq!(ShapeError::WrongCount { expected: 2, found: 1 }.to_string(), "expected 2 values, found 1");
    assert_eq!(ShapeError::BadLength(-1.0).to_string(), "bad length: -1");
}

#[test]
fn a_whole_drawing() -> Result<(), Box<dyn Error>> {
    let shapes = registry().build_all("rectangle 2 3\n\n   \ncircle 1\nrectangle 1 1\n")?;
    assert_eq!(shapes.len(), 3, "empty lines are skipped");
    assert_close(total_area(&shapes), 7.0 + PI);
    assert_close(total_area(&[]), 0.0);
    Ok(())
}

#[test]
fn a_drawing_stops_at_the_first_error() {
    let error = registry().build_all("circle 1\nblob 1\ncircle x").unwrap_err();
    assert_eq!(error, ShapeError::UnknownShape("blob".to_string()));
}
