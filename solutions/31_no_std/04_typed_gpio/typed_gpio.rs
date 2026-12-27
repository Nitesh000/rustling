// typed_gpio: Pins that can't be used wrongly (one possible solution)

#![no_std]

use core::cell::Cell;
use core::marker::PhantomData;

/// The registers of our chip. After a reset everything is 0.
#[derive(Debug, Default)]
pub struct Registers {
    /// 1 = output, 0 = input.
    pub direction: Cell<u32>,
    /// The voltage of the outputs, 1 = high.
    pub output: Cell<u32>,
    /// The voltage that the chip measures at its pins.
    pub input: Cell<u32>,
}

/// The mode of a pin. These types have no values at run time.
pub enum Input {}
pub enum Output {}

/// One pin in the mode `MODE`.
///
/// An input has no voltage to set:
///
/// ```compile_fail,E0599
/// let registers = typed_gpio::Registers::default();
/// let pin = typed_gpio::Pin::new(&registers, 3);
/// pin.set_high();
/// ```
///
/// And an output has nothing to measure:
///
/// ```compile_fail,E0599
/// let registers = typed_gpio::Registers::default();
/// let pin = typed_gpio::Pin::new(&registers, 3).into_output();
/// pin.is_high();
/// ```
pub struct Pin<'a, MODE> {
    registers: &'a Registers,
    number: u8,
    mode: PhantomData<MODE>,
}

// What every pin can do, in private.
impl<'a, MODE> Pin<'a, MODE> {
    fn mask(&self) -> u32 {
        1 << self.number
    }

    /// Consumes the pin, so nobody can go on using it in the old mode.
    fn into_mode<NEW>(self) -> Pin<'a, NEW> {
        Pin { registers: self.registers, number: self.number, mode: PhantomData }
    }
}

/// Read, change, write back: all other bits keep their values.
fn modify(register: &Cell<u32>, change: impl FnOnce(u32) -> u32) {
    register.set(change(register.get()));
}

impl<'a> Pin<'a, Input> {
    /// Takes a pin after a reset, when all pins are inputs.
    ///
    /// Panics if there is no such pin.
    pub fn new(registers: &'a Registers, number: u8) -> Self {
        assert!(number < 32, "there are only 32 pins");
        Pin { registers, number, mode: PhantomData }
    }

    /// Makes this pin an output. It starts low, whatever was set before, and
    /// it must never be high for a moment.
    pub fn into_output(self) -> Pin<'a, Output> {
        // The order matters: first low, then switch the pin on.
        modify(&self.registers.output, |bits| bits & !self.mask());
        modify(&self.registers.direction, |bits| bits | self.mask());
        self.into_mode()
    }

    /// Measures the voltage at the pin.
    pub fn is_high(&self) -> bool {
        self.registers.input.get() & self.mask() != 0
    }
}

impl<'a> Pin<'a, Output> {
    /// Makes this pin an input again.
    pub fn into_input(self) -> Pin<'a, Input> {
        modify(&self.registers.direction, |bits| bits & !self.mask());
        self.into_mode()
    }

    pub fn set_high(&self) {
        modify(&self.registers.output, |bits| bits | self.mask());
    }

    pub fn set_low(&self) {
        modify(&self.registers.output, |bits| bits & !self.mask());
    }

    pub fn toggle(&self) {
        modify(&self.registers.output, |bits| bits ^ self.mask());
    }
}
