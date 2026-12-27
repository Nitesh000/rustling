// ref_cells: Borrow rules while the program runs (one possible solution)

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Account {
    pub cents: u64,
}

pub type SharedAccount = Rc<RefCell<Account>>;

pub fn open_account(cents: u64) -> SharedAccount {
    Rc::new(RefCell::new(Account { cents }))
}

#[derive(Debug, PartialEq)]
pub struct NotEnoughMoney;

/// Moves money. If there is not enough, nothing changes.
pub fn transfer(from: &SharedAccount, to: &SharedAccount, cents: u64) -> Result<(), NotEnoughMoney> {
    // `from` and `to` can be the same account. Two guards at the same time
    // would then be two writers for one value. So every borrow here is short:
    // each guard goes away before the next one is made.
    if from.borrow().cents < cents {
        return Err(NotEnoughMoney);
    }
    from.borrow_mut().cents -= cents;
    to.borrow_mut().cents += cents;
    Ok(())
}

/// Exchange rates. Asking the central bank is slow, so we remember the answers.
#[derive(Default)]
pub struct Rates {
    known: RefCell<HashMap<String, u32>>,
    questions: Cell<u32>,
}

impl Rates {
    /// The rate for a currency like "EUR". Asks the central bank only once for
    /// every currency.
    pub fn rate(&self, currency: &str) -> u32 {
        // The guard of `match self.known.borrow()...` lives until the end of
        // the whole `match`. In a `let` line, it is gone at the semicolon.
        // `copied` takes the number out, so that nothing stays borrowed.
        let known = self.known.borrow().get(currency).copied();
        if let Some(rate) = known {
            return rate;
        }
        let rate = self.ask_central_bank(currency);
        self.known.borrow_mut().insert(currency.to_string(), rate);
        rate
    }

    /// How often we have asked the central bank.
    pub fn questions(&self) -> u32 {
        self.questions.get()
    }

    fn ask_central_bank(&self, currency: &str) -> u32 {
        self.questions.set(self.questions.get() + 1);
        currency.bytes().map(u32::from).sum()
    }
}
