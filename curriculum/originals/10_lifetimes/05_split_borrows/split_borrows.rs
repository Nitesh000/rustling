// split_borrows: Two parts at the same time
//
// You may borrow two different fields of a struct at the same time, even if
// both are changed:
//
//     let names = &mut game.names;
//     let round = &mut game.round;     // fine, another field
//
// But a call like `self.save()` borrows ALL of `self`. The compiler checks
// each function on its own, and the signature `&mut self` says "I may touch
// everything". For the same reason, `&mut list[0]` borrows the whole list, not
// one element.
//
// Ways out that you will use again and again:
//
// - Give a helper only the fields that it needs, not `self`.
// - `list.get_disjoint_mut([a, b])` returns several `&mut` at once, or an
//   error if two positions are the same or one doesn't exist.
//
// `clone()` often makes the error go away too, but then you change the copy,
// or pay for a copy that nobody needs.
//
// YOUR TASK: make the two methods compile, without cloning players.
//
// Check it:  cargo run -- check split_borrows
// Stuck?     cargo run -- hint split_borrows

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

impl Game {
    fn write_log(&mut self, text: String) {
        self.log.push(format!("round {}: {text}", self.round));
    }

    /// Every player loses health, but nobody goes below 0. Each one gets a
    /// line in the log, such as "round 3: Ada has 7 left".
    pub fn poison(&mut self, damage: u32) {
        for player in &mut self.players {
            player.health = player.health.saturating_sub(damage);
            self.write_log(format!("{} has {} left", player.name, player.health));
        }
    }

    /// One player gives health to another one. Returns false and changes
    /// nothing if a player doesn't exist, if both are the same, or if the
    /// giver would have nothing left.
    pub fn give_health(&mut self, from: usize, to: usize, amount: u32) -> bool {
        let giver = &mut self.players[from];
        let taker = &mut self.players[to];
        if giver.health <= amount {
            return false;
        }
        giver.health -= amount;
        taker.health += amount;
        true
    }
}
