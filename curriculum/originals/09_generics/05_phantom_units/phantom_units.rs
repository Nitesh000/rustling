// phantom_units: Meters are not feet
//
// In 1999 a space probe was lost at Mars. One program calculated in pounds, the
// other one in newtons, and both used plain numbers. Types can prevent this:
//
//     Length<Meters> + Length<Feet>     // should not compile
//
// Both hold one f64. The unit exists only in the type, and costs no memory.
// But Rust refuses a type parameter that no field uses. `PhantomData<U>` is an
// empty field for this case: "treat me as if I had a U inside".
//
// YOUR TASK: three things are wrong with `Length`.
//
//   1. It adds different units without converting them.
//   2. `to` doesn't convert yet.
//   3. It is as small as a number, but it can't be copied like a number. And
//      this must work for units that others define, without asking them for more.
//
// Check it:  cargo run -- check phantom_units
// Stuck?     cargo run -- hint phantom_units

use std::marker::PhantomData;
use std::ops::Add;

pub trait Unit {
    /// How many meters one of this unit is.
    const IN_METERS: f64;
    const SYMBOL: &'static str;
}

// Nobody ever creates a value of these types. They are only names.
pub enum Meters {}
pub enum Feet {}

impl Unit for Meters {
    const IN_METERS: f64 = 1.0;
    const SYMBOL: &'static str = "m";
}

impl Unit for Feet {
    const IN_METERS: f64 = 0.3048;
    const SYMBOL: &'static str = "ft";
}

#[derive(Clone, Copy)]
pub struct Length<U> {
    value: f64,
    unit: PhantomData<U>,
}

impl<U: Unit> Length<U> {
    pub fn new(value: f64) -> Length<U> {
        Length { value, unit: PhantomData }
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    /// The number and the unit: "2.5 m".
    pub fn show(&self) -> String {
        format!("{} {}", self.value, U::SYMBOL)
    }

    /// The same length in another unit: 1 foot becomes 0.3048 meters.
    pub fn to<V: Unit>(self) -> Length<V> {
        Length::new(self.value)
    }
}

impl<U: Unit, V: Unit> Add<Length<V>> for Length<U> {
    type Output = Length<U>;

    fn add(self, other: Length<V>) -> Length<U> {
        Length::new(self.value + other.value)
    }
}
