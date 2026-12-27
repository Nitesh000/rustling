// visibility: Who may touch the money? (one possible solution)

#[derive(Default)]
pub struct Account {
    // Private: only this file can change it, so it always matches the history.
    balance_cents: i64,
    history: Vec<i64>,
}

impl Account {
    pub fn new() -> Account {
        Account::default()
    }

    /// Changes the balance without asking any questions.
    fn book(&mut self, cents: i64) {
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
    pub fn balance(&self) -> i64 {
        self.balance_cents
    }

    /// All bookings, oldest first. For the audit in this crate only.
    // `pub` would turn an internal detail into a promise to every user.
    pub(crate) fn history(&self) -> &[i64] {
        &self.history
    }
}
