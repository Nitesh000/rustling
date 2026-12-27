// methods: Who holds the thermostat?
//
// Functions that belong to a type live in an `impl` block. The first parameter
// decides what a call does with the value:
//
//     fn area(&self) -> u32          // looks at it
//     fn grow(&mut self, by: u32)    // changes it
//     fn into_text(self) -> String   // uses it up: the caller loses it
//     fn new(size: u32) -> Square    // no self: called as Square::new(3)
//
// Ask for as little as you need. Most methods take `&self`.
//
// The program below compiles, but the tests in tests.rs use the thermostat in
// a way that its methods don't allow. That is a real situation: you often
// notice a wrong method signature only when somebody calls it.
//
// YOUR TASK: repair the signatures of the methods. Don't change the tests.
//
// Check it:  cargo run -- check methods
// Stuck?     cargo run -- hint methods

pub struct Thermostat {
    room: String,
    target: i32,
}

impl Thermostat {
    pub fn new(room: &str, target: i32) -> Thermostat {
        Thermostat { room: room.to_string(), target }
    }

    /// The temperature we want, in degrees Celsius.
    pub fn target(self) -> i32 {
        self.target
    }

    /// Raises the target, but never above 30 degrees.
    pub fn warmer(mut self, degrees: i32) {
        self.target = (self.target + degrees).min(30);
    }

    /// True if the heating has to run at this room temperature.
    pub fn should_heat(self, current: i32) -> bool {
        current < self.target
    }

    /// Takes the thermostat off the wall and returns the name of its room.
    pub fn into_room(self) -> String {
        self.room
    }
}
