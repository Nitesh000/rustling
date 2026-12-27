// fixed_point: Fractions without floats (one possible solution)

#![no_std]

use core::fmt;
use core::ops::{Add, Mul};

/// The number of bits behind the point.
const FRACTION: u32 = 16;

/// Half of 1.0. Adding it before a shift turns "round down" into "nearest".
const HALF: i64 = 1 << (FRACTION - 1);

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

    /// The one place that goes back from 64 to 32 bits.
    fn saturate(wide: i64) -> Self {
        Fixed(wide.clamp(i32::MIN.into(), i32::MAX.into()) as i32)
    }

    /// Divides. `None` if `other` is zero. For this function the result may be
    /// cut off instead of rounded.
    pub fn checked_div(self, other: Fixed) -> Option<Fixed> {
        // A quotient loses the factor completely. So it is multiplied in first,
        // because after the division the fraction would already be gone.
        let wide = i64::from(self.0) << FRACTION;
        wide.checked_div(other.0.into()).map(Fixed::saturate)
    }

    /// The nearest whole number. Exactly half goes up: 2.5 to 3, -2.5 to -2.
    pub fn round(self) -> i32 {
        ((i64::from(self.0) + HALF) >> FRACTION) as i32
    }
}

impl Add for Fixed {
    type Output = Fixed;

    fn add(self, other: Fixed) -> Fixed {
        Fixed(self.0.saturating_add(other.0))
    }
}

impl Mul for Fixed {
    type Output = Fixed;

    fn mul(self, other: Fixed) -> Fixed {
        // i32 * i32 always fits into an i64, and HALF does too.
        let wide = i64::from(self.0) * i64::from(other.0);
        Fixed::saturate((wide + HALF) >> FRACTION)
    }
}

/// Prints three decimal places, rounded: `2.500`, `-0.250`. No floats!
impl fmt::Display for Fixed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Sign and size separately, or -0.25 would lose its minus.
        let size = u64::from(self.0.unsigned_abs());
        let thousandths = (size * 1000 + HALF as u64) >> FRACTION;
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}{}.{:03}", thousandths / 1000, thousandths % 1000)
    }
}
