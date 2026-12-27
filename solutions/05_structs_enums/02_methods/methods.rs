// methods: Who holds the thermostat? (one possible solution)

pub struct Thermostat {
    room: String,
    target: i32,
}

impl Thermostat {
    pub fn new(room: &str, target: i32) -> Thermostat {
        Thermostat { room: room.to_string(), target }
    }

    /// The temperature we want, in degrees Celsius.
    pub fn target(&self) -> i32 {
        self.target
    }

    /// Raises the target, but never above 30 degrees.
    // With `mut self` the method changed its own thermostat and then threw it
    // away. `&mut self` changes the one that the caller keeps.
    pub fn warmer(&mut self, degrees: i32) {
        self.target = (self.target + degrees).min(30);
    }

    /// True if the heating has to run at this room temperature.
    pub fn should_heat(&self, current: i32) -> bool {
        current < self.target
    }

    /// Takes the thermostat off the wall and returns the name of its room.
    // This one is right: it gives the String away, so the thermostat is gone.
    // The prefix `into_` is the usual way to say so.
    pub fn into_room(self) -> String {
        self.room
    }
}
