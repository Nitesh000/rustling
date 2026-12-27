// cache_friendly: Keep together what is used together
//
// The processor never fetches a single number from memory. It fetches a block
// of 64 bytes, a cache line. If the next number is in the same block, it is
// practically free. If not, the processor waits for about 100 calculations.
//
//     Vec<Unit>          [health x y portrait..........][health x y portrait...
//     health: Vec<u32>   [health health health health health health health ...
//
// The first layout is an "array of structs", the second a "struct of arrays".
// A loop that needs only `health` finds 16 of them in every block of the
// second layout.
//
// YOUR TASK: change the inside of `Army` to one `Vec` per field. The public
// functions stay the same. `probe.read(&value)` returns the value and counts
// the slow fetches: read every `health` in a loop through it, as now.
//
// Check it:  cargo run -- check cache_friendly
// Stuck?     cargo run -- hint cache_friendly

mod probe;
pub use probe::Probe;

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub health: u32,
    pub x: f32,
    pub y: f32,
    pub portrait: [u8; 64],
}

#[derive(Default)]
pub struct Army {
    units: Vec<Unit>,
}

impl Army {
    pub fn push(&mut self, unit: Unit) {
        self.units.push(unit);
    }

    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A copy of one unit.
    pub fn get(&self, index: usize) -> Option<Unit> {
        self.units.get(index).cloned()
    }

    /// How many units have health left?
    pub fn alive(&self, probe: &mut Probe) -> usize {
        self.units.iter().filter(|unit| probe.read(&unit.health) > 0).count()
    }

    /// Everybody loses `damage` health, but nobody goes below 0.
    pub fn damage_all(&mut self, damage: u32, probe: &mut Probe) {
        for unit in &mut self.units {
            unit.health = probe.read(&unit.health).saturating_sub(damage);
        }
    }

    /// Removes the units without health. The others keep their order.
    pub fn remove_dead(&mut self) {
        self.units.retain(|unit| unit.health > 0);
    }
}
