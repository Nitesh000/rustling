// operators: Teach + and * new types
//
// Operators are traits. `a + b` calls `a.add(b)` from the trait `Add`, and the
// type `Output` says what comes out:
//
//     impl Add for Euro {
//         type Output = Euro;
//         fn add(self, other: Euro) -> Euro { Euro(self.0 + other.0) }
//     }
//
// The two sides can have different types: `impl Mul<u32> for Euro` allows
// `price * 3`. It does not allow `3 * price`. `a += b` has its own trait,
// `AddAssign`.
//
// A small game moves things with the 2D vector below. `+` works already.
//
// YOUR TASK: make `advance` and `middle` compile without changing them, and
// also support `a - b`. Read the errors one by one: they name the traits that
// are missing.
//
// Check it:  cargo run -- check operators
// Stuck?     cargo run -- hint operators

use std::ops::Add;

#[derive(Debug, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

/// Moves something for `seconds` and returns the new position and velocity.
pub fn advance(mut position: Vec2, mut velocity: Vec2, gravity: Vec2, seconds: f64) -> (Vec2, Vec2) {
    velocity += gravity * seconds;
    position += velocity * seconds;
    (position, velocity)
}

/// The point in the middle between `a` and `b`.
pub fn middle(a: Vec2, b: Vec2) -> Vec2 {
    0.5 * (a + b)
}
