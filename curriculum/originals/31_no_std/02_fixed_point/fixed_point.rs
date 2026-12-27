// fixed_point: Fractions without floats
//
// Many small chips can't calculate with floats, or only very slowly. They use
// whole numbers and agree on a unit. Here the unit is 1/65536: the upper 16
// bits of an `i32` are the whole part and the lower 16 bits the fraction.
//
//     1.0  is stored as  65536
//     2.5  is stored as  163840     (2.5 * 65536)
//
// Adding just works. But look at a product: (a * 65536) * (b * 65536) has the
// factor 65536 twice, so you have to divide by it once. And in between, the
// number needs up to 64 bits.
//
// YOUR TASK: write the missing functions.
// - A result between two units goes to the nearest one.
// - A result that is too big or too small stops at MAX or MIN. An engine that
//   suddenly runs backwards because of an overflow is a real danger.
//
// Check it:  cargo run -- check fixed_point
// Stuck?     cargo run -- hint fixed_point

#![no_std]

use core::fmt;
use core::ops::{Add, Mul};

/// The number of bits behind the point.
const FRACTION: u32 = 16;

/// A number from -32768 to almost 32768 in steps of 1/65536.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed(i32);

impl Fixed {
    pub const MAX: Fixed = Fixed(i32::MAX);
    pub const MIN: Fixed = Fixed(i32::MIN);

    pub const fn from_int(n: i16) -> Self {
        Fixed((n as i32) << FRACTION)
    }

    /// The stored number, for tests and for sending it somewhere.
    pub const fn to_bits(self) -> i32 {
        self.0
    }

    pub const fn from_bits(bits: i32) -> Self {
        Fixed(bits)
    }

    /// Divides. `None` if `other` is zero. For this function the result may be
    /// cut off instead of rounded.
    pub fn checked_div(self, other: Fixed) -> Option<Fixed> {
        // TODO
        todo!("{} / {}", self.0, other.0)
    }

    /// The nearest whole number. Exactly half goes up: 2.5 to 3, -2.5 to -2.
    pub fn round(self) -> i32 {
        // TODO
        todo!("round {}", self.0)
    }
}

impl Add for Fixed {
    type Output = Fixed;

    fn add(self, other: Fixed) -> Fixed {
        // TODO
        todo!("{} + {}", self.0, other.0)
    }
}

impl Mul for Fixed {
    type Output = Fixed;

    fn mul(self, other: Fixed) -> Fixed {
        // TODO
        todo!("{} * {}", self.0, other.0)
    }
}

/// Prints three decimal places, rounded: `2.500`, `-0.250`. No floats!
impl fmt::Display for Fixed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO
        let _ = f;
        todo!("print {}", self.0)
    }
}
