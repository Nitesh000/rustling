// split_borrows: Two parts at the same time (one possible solution)

#[derive(Debug, PartialEq)]
pub struct Player {
    pub name: String,
    pub health: u32,
}

pub struct Game {
    pub players: Vec<Player>,
    pub log: Vec<String>,
    pub round: u32,
}

/// Takes only what it needs. So it can run while the players are borrowed.
fn write_log(log: &mut Vec<String>, round: u32, text: &str) {
    log.push(format!("round {round}: {text}"));
}

impl Game {
    /// Every player loses health, but nobody goes below 0. Each one gets a
    /// line in the log, such as "round 3: Ada has 7 left".
    pub fn poison(&mut self, damage: u32) {
        for player in &mut self.players {
            player.health = player.health.saturating_sub(damage);
            // `self.players` and `self.log` are different fields, and here the
            // compiler can see that.
            let text = format!("{} has {} left", player.name, player.health);
            write_log(&mut self.log, self.round, &text);
        }
    }

    /// One player gives health to another one. Returns false and changes
    /// nothing if a player doesn't exist, if both are the same, or if the
    /// giver would have nothing left.
    pub fn give_health(&mut self, from: usize, to: usize, amount: u32) -> bool {
        // This one call covers "doesn't exist" and "both are the same".
        let Ok([giver, taker]) = self.players.get_disjoint_mut([from, to]) else {
            return false;
        };
        if giver.health <= amount {
            return false;
        }
        giver.health -= amount;
        taker.health += amount;
        true
    }
}
