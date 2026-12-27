use no_std_core::{BadReading, distance, parse, report};

#[test]
fn still_a_no_std_crate() {
    let code: Vec<&str> = include_str!("no_std_core.rs").lines().map(str::trim).collect();
    assert!(code.contains(&"#![no_std]"), "the chip has no std, so the attribute must stay");
    assert!(!code.iter().any(|l| l.starts_with("extern crate std")), "that brings std back, and the chip has none");
}

#[test]
fn reads_and_reports() {
    let sensors = parse("kitchen 21\ncellar -3\nkitchen 24\nkitchen 22").unwrap();
    assert_eq!(sensors["kitchen"], [21, 24, 22]);
    assert_eq!(report(&sensors), "cellar: -3..-3\nkitchen: 21..24");
}

#[test]
fn bad_lines_are_errors() {
    assert_eq!(parse("kitchen 21\nkitchen"), Err(BadReading { line: 2 }));
    assert_eq!(parse("kitchen warm"), Err(BadReading { line: 1 }));
}

#[test]
fn works_with_error_handling_of_normal_programs() {
    let err: Box<dyn std::error::Error> = Box::new(BadReading { line: 4 });
    assert_eq!(err.to_string(), "line 4 is not a reading");
}

#[test]
fn distances() {
    assert_eq!(distance(3, 4), 5);
    assert_eq!(distance(-1, 1), 1, "1.41 rounded down");
    assert_eq!(distance(0, 0), 0);
    assert_eq!(distance(-40_000, 30_000), 50_000, "the squares don't fit into 32 bits");
    assert_eq!(distance(i32::MIN, i32::MIN), 3_037_000_499);
}
