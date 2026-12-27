use phantom_units::{Feet, Length, Meters, Unit};
use std::marker::PhantomData;
use std::ops::Add;

/// A unit from another crate, without any derive.
enum Miles {}

impl Unit for Miles {
    const IN_METERS: f64 = 1609.344;
    const SYMBOL: &'static str = "mi";
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "expected {b}, got {a}");
}

#[test]
fn the_same_unit_can_be_added() {
    let sum = Length::<Feet>::new(1.5) + Length::<Feet>::new(2.0);
    assert_eq!(sum.show(), "3.5 ft");
}

// This finds out if `Length<U> + Length<V>` compiles. If the first `impl` fits,
// Rust prefers it. If not, it falls back to the trait.
struct CanAdd<U, V>(PhantomData<(U, V)>);

impl<U, V> CanAdd<U, V>
where
    Length<U>: Add<Length<V>>,
{
    fn answer(&self) -> bool {
        true
    }
}

trait Fallback {
    fn answer(&self) -> bool;
}

impl<U, V> Fallback for CanAdd<U, V> {
    fn answer(&self) -> bool {
        false
    }
}

#[test]
fn different_units_cannot_be_added() {
    assert!(CanAdd::<Meters, Meters>(PhantomData).answer(), "Length<Meters> + Length<Meters> must compile");
    assert!(!CanAdd::<Meters, Feet>(PhantomData).answer(), "Length<Meters> + Length<Feet> must not compile");
}

#[test]
fn to_converts_the_number() {
    let meters: Length<Meters> = Length::<Feet>::new(10.0).to();
    assert_close(meters.value(), 3.048);
    assert_close(meters.to::<Feet>().value(), 10.0);
    assert_close(Length::<Miles>::new(1.0).to::<Feet>().value(), 5280.0);
    assert_close(meters.to::<Meters>().value(), 3.048);
}

#[test]
fn a_length_can_be_copied_whatever_its_unit() {
    let trip = Length::<Miles>::new(2.0);
    let there_and_back = trip + trip; // `trip` must not be moved here
    assert_close(there_and_back.value(), 4.0);
    assert_close(trip.value(), 2.0);
}

#[test]
fn the_unit_costs_no_memory() {
    assert_eq!(size_of::<Length<Meters>>(), size_of::<f64>());
}
