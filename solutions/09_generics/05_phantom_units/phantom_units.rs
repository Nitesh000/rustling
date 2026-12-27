// phantom_units: Meters are not feet (one possible solution)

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

pub struct Length<U> {
    value: f64,
    unit: PhantomData<U>,
}

// `#[derive(Clone, Copy)]` writes `impl<U: Copy> Copy for Length<U>`. It puts
// a bound on every type parameter, even if no value of that type is stored. So
// we write both by hand, without a bound.
impl<U> Clone for Length<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for Length<U> {}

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
        Length::new(self.value * U::IN_METERS / V::IN_METERS)
    }
}

// One parameter for both sides, so both must have the same unit.
impl<U: Unit> Add for Length<U> {
    type Output = Length<U>;

    fn add(self, other: Length<U>) -> Length<U> {
        Length::new(self.value + other.value)
    }
}
