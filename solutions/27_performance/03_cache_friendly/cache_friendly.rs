// cache_friendly: Keep together what is used together (one possible solution)

mod probe;
pub use probe::Probe;

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub health: u32,
    pub x: f32,
    pub y: f32,
    pub portrait: [u8; 64],
}

// Entry number i of every column belongs to unit number i. The columns are
// private, so only this file has to keep them equally long.
#[derive(Default)]
pub struct Army {
    health: Vec<u32>,
    x: Vec<f32>,
    y: Vec<f32>,
    portrait: Vec<[u8; 64]>,
}

impl Army {
    pub fn push(&mut self, unit: Unit) {
        // Taking the unit apart like this stops compiling when somebody adds a
        // field to `Unit`, so no column can be forgotten.
        let Unit { health, x, y, portrait } = unit;
        self.health.push(health);
        self.x.push(x);
        self.y.push(y);
        self.portrait.push(portrait);
    }

    pub fn len(&self) -> usize {
        self.health.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A copy of one unit.
    pub fn get(&self, index: usize) -> Option<Unit> {
        Some(Unit {
            health: *self.health.get(index)?,
            x: self.x[index],
            y: self.y[index],
            portrait: self.portrait[index],
        })
    }

    /// How many units have health left?
    pub fn alive(&self, probe: &mut Probe) -> usize {
        self.health.iter().filter(|health| probe.read(*health) > 0).count()
    }

    /// Everybody loses `damage` health, but nobody goes below 0.
    pub fn damage_all(&mut self, damage: u32, probe: &mut Probe) {
        for health in &mut self.health {
            *health = probe.read(health).saturating_sub(damage);
        }
    }

    /// Removes the units without health. The others keep their order.
    pub fn remove_dead(&mut self) {
        // The other columns need the old health values, so health goes last.
        keep_alive(&mut self.x, &self.health);
        keep_alive(&mut self.y, &self.health);
        keep_alive(&mut self.portrait, &self.health);
        self.health.retain(|&health| health > 0);
    }
}

/// Keeps the entries of a column whose unit has health left.
fn keep_alive<T>(column: &mut Vec<T>, health: &[u32]) {
    let mut health = health.iter();
    column.retain(|_| health.next().is_some_and(|&health| health > 0));
}
