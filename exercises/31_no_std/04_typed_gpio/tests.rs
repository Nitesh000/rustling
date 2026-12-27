use typed_gpio::{Input, Output, Pin, Registers};

/// Other parts of the program already use some pins.
fn busy() -> Registers {
    let r = Registers::default();
    r.direction.set(0b1000_0001);
    r.output.set(0b1000_0001);
    r
}

#[test]
fn an_output_can_be_switched() {
    let r = busy();
    let led = Pin::new(&r, 3).into_output();
    assert_eq!(r.direction.get(), 0b1000_1001, "bit 3 of `direction` is on, and the others stay as they were");
    led.set_high();
    assert_eq!(r.output.get(), 0b1000_1001, "bit 3 of `output` is on, and the others stay as they were");
    led.set_high();
    assert_eq!(r.output.get(), 0b1000_1001, "high twice is still high");
    led.set_low();
    assert_eq!(r.output.get(), 0b1000_0001);
    led.set_low();
    assert_eq!(r.output.get(), 0b1000_0001, "low twice is still low");
}

#[test]
fn toggle_changes_one_bit() {
    let r = busy();
    let led = Pin::new(&r, 31).into_output();
    led.toggle();
    assert_eq!(r.output.get(), 1 << 31 | 0b1000_0001);
    led.toggle();
    assert_eq!(r.output.get(), 0b1000_0001);
}

#[test]
fn a_new_output_is_low() {
    let r = busy();
    r.output.set(r.output.get() | 1 << 5); // left over from an earlier user of pin 5
    let _motor = Pin::new(&r, 5).into_output();
    assert_eq!(r.output.get(), 0b1000_0001, "the motor starts as soon as the pin becomes an output");
}

#[test]
fn an_input_measures() {
    let r = busy();
    let button = Pin::new(&r, 2);
    assert!(!button.is_high());
    r.input.set(0b0000_0100);
    assert!(button.is_high());
    r.input.set(!0b0000_0100);
    assert!(!button.is_high(), "only bit 2 counts");
}

#[test]
fn a_pin_can_change_its_mode() {
    let r = busy();
    let pin: Pin<Output> = Pin::new(&r, 4).into_output();
    pin.set_high();
    let pin: Pin<Input> = pin.into_input();
    assert_eq!(r.direction.get(), 0b1000_0001, "bit 4 of `direction` is off again, and the others stay");
    r.input.set(1 << 4);
    assert!(pin.is_high());
}

#[test]
fn the_mode_costs_nothing() {
    assert_eq!(size_of::<Pin<Output>>(), size_of::<(&Registers, u8)>());
}
