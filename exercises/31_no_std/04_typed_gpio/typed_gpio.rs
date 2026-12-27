// typed_gpio: Pins that can't be used wrongly
//
// A chip is controlled through registers: numbers at fixed addresses, where
// each bit has a meaning. Here bit 3 of `direction` makes pin 3 an output, and
// bit 3 of `output` sets its voltage. All 32 pins share these registers, so
// changing one bit means: read, change the bit, write back.
//
//     r.output.set(r.output.get() | (1 << 3));      // bit 3 on
//     r.output.set(r.output.get() & !(1 << 3));     // bit 3 off
//
// Setting the voltage of a pin that is an input does nothing, and you search
// for hours. The crates for real chips put the mode into the TYPE. Then
// `set_high` only exists for `Pin<Output>`, and at run time it costs nothing.
//
// YOUR TASK:
// 1. Write the bodies. No other pin may notice anything.
// 2. Now all methods exist for all pins. Move them, so that the examples in the
//    comment of `Pin` don't compile any more. This is checked, too.
//
// (On a real chip these would be volatile accesses to an address, and an
// interrupt between reading and writing back is one more problem to solve.)
//
// Check it:  cargo run -- check typed_gpio
// Stuck?     cargo run -- hint typed_gpio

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

impl<'a> Pin<'a, Input> {
    /// Takes a pin after a reset, when all pins are inputs.
    ///
    /// Panics if there is no such pin.
    pub fn new(registers: &'a Registers, number: u8) -> Self {
        assert!(number < 32, "there are only 32 pins");
        Pin { registers, number, mode: PhantomData }
    }
}

impl<'a, MODE> Pin<'a, MODE> {
    /// Makes this pin an output. It starts low, whatever was set before, and
    /// it must never be high for a moment.
    pub fn into_output(self) -> Pin<'a, Output> {
        // TODO
        todo!("make pin {} an output", self.number)
    }

    /// Makes this pin an input again.
    pub fn into_input(self) -> Pin<'a, Input> {
        // TODO
        todo!("make pin {} an input", self.number)
    }

    pub fn set_high(&self) {
        // TODO
        todo!("set pin {} in {:?}", self.number, self.registers)
    }

    pub fn set_low(&self) {
        // TODO
        todo!("clear pin {}", self.number)
    }

    pub fn toggle(&self) {
        // TODO
        todo!("toggle pin {}", self.number)
    }

    /// Measures the voltage at the pin.
    pub fn is_high(&self) -> bool {
        // TODO
        todo!("measure pin {}", self.number)
    }
}
