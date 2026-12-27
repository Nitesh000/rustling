// visibility: Who may touch the money?
//
// Everything in Rust is private until you say otherwise. Private means: only
// this module and the modules inside it can use it. You choose how far to open:
//
//     fn a()              // this module only
//     pub(crate) fn b()   // everywhere in this crate, but not for users of it
//     pub fn c()          // everybody
//
// Struct fields follow the same rules. A public field is a promise: from then
// on anybody can write any value into it, and you can't check it.
//
// Three parties work with `Account`:
//   - this file, which keeps the balance and the history in step,
//   - audit.rs in the same crate, which reads the history,
//   - users of the crate, who deposit, withdraw and read the balance.
//
// YOUR TASK: give every field and every method the smallest visibility that
// works for all three. The code doesn't compile at the moment. The quick way
// to repair it is `pub` everywhere, but lib.rs has examples of code that users
// must not be able to write.
//
// Check it:  cargo run -- check visibility
// Stuck?     cargo run -- hint visibility

#[derive(Default)]
pub struct Account {
    pub balance_cents: i64,
    history: Vec<i64>,
}

impl Account {
    fn new() -> Account {
        Account::default()
    }

    /// Changes the balance without asking any questions.
    pub fn book(&mut self, cents: i64) {
        self.balance_cents += cents;
        self.history.push(cents);
    }

    pub fn deposit(&mut self, cents: u32) {
        self.book(i64::from(cents));
    }

    /// Returns false, and changes nothing, if there isn't enough money.
    pub fn withdraw(&mut self, cents: u32) -> bool {
        let enough = self.balance_cents >= i64::from(cents);
        if enough {
            self.book(-i64::from(cents));
        }
        enough
    }

    /// The current balance in cents.
    fn balance(&self) -> i64 {
        self.balance_cents
    }

    /// All bookings, oldest first. For the audit in this crate only.
    fn history(&self) -> &[i64] {
        &self.history
    }
}
