// ref_cells: Borrow rules while the program runs
//
// An `Rc` only lends its value for reading. A `RefCell` inside allows changes,
// and it checks the borrow rules while the program runs:
//
//     let cell = RefCell::new(5);
//     *cell.borrow_mut() += 1;       // one writer, or
//     println!("{}", cell.borrow()); // any number of readers
//
// The rules are the same as always, but now breaking them is a panic: "already
// borrowed". What `borrow()` returns is a guard, and the borrow lasts until the
// guard goes away. For a guard without a name, that can be later than you think.
//
// YOUR TASK: this code compiles, and the bank has tested it a little. In real
// life it panics in both functions. Find out when, and repair it.
//
// Check it:  cargo run -- check ref_cells
// Stuck?     cargo run -- hint ref_cells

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
    let mut from = from.borrow_mut();
    let mut to = to.borrow_mut();
    if from.cents < cents {
        return Err(NotEnoughMoney);
    }
    from.cents -= cents;
    to.cents += cents;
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
        match self.known.borrow().get(currency) {
            Some(rate) => *rate,
            None => {
                let rate = self.ask_central_bank(currency);
                self.known.borrow_mut().insert(currency.to_string(), rate);
                rate
            }
        }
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
