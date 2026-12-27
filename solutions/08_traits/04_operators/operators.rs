// operators: Teach + and * new types (one possible solution)

use std::ops::{Add, AddAssign, Mul, Sub};

// `Copy`, because operators take their operands by value. Without it, `a + b`
// would use up `a` and `b`, which nobody expects from numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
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

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x - other.x, y: self.y - other.y }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Vec2) {
        // Built on `+`, so the two can never disagree.
        *self = *self + other;
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, factor: f64) -> Vec2 {
        Vec2 { x: self.x * factor, y: self.y * factor }
    }
}

// `0.5 * v` starts with an f64, so the trait is implemented for f64. That is
// allowed because `Vec2` is our own type.
impl Mul<Vec2> for f64 {
    type Output = Vec2;

    fn mul(self, v: Vec2) -> Vec2 {
        v * self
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
