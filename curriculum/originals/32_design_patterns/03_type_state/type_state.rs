// type_state: What must not happen doesn't compile
//
// A payment is first new, then authorized by the bank, then captured (the
// money moves). The code below checks the state at run time, and a mistake is
// a panic in production. With the state in the TYPE, a mistake doesn't compile:
//
//     struct Door<State> { state: State }
//     struct Open;
//     struct Closed;
//
//     impl Door<Open> {
//         fn close(self) -> Door<Closed> { ... }   // only an open door has this
//     }
//
// `self` without `&` uses up the old value. Nobody can go on with it.
//
// YOUR TASK: turn the three states into types: `Payment<New>`,
// `Payment<Authorized>` and `Payment<Captured>`. A captured payment has a
// receipt number, and no other state has one. No `panic!` should be left. The
// examples below are tests too: some must compile, the others must not.
//
// Check it:  cargo run -- check type_state
// Stuck?     cargo run -- hint type_state

/// A payment. The normal way works:
///
/// ```
/// use type_state::Payment;
/// let payment = Payment::new(1999);
/// let payment = payment.authorize("bank-7").capture(42);
/// assert_eq!(payment.cents(), 1999);
/// assert_eq!(payment.receipt(), 42);
/// ```
///
/// Money can't move before the bank agrees:
///
/// ```compile_fail
/// type_state::Payment::new(1999).capture(42);
/// ```
///
/// A new payment has no receipt:
///
/// ```compile_fail
/// type_state::Payment::new(1999).receipt();
/// ```
///
/// Nobody pays twice:
///
/// ```compile_fail
/// let payment = type_state::Payment::new(1999).authorize("bank-7");
/// payment.capture(42);
/// payment.capture(43);
/// ```
///
/// What is paid can't be cancelled:
///
/// ```compile_fail
/// type_state::Payment::new(1999).authorize("bank-7").capture(42).cancel();
/// ```
#[derive(Debug, Clone)]
pub struct Payment {
    cents: u64,
    state: State,
}

#[derive(Debug, Clone)]
pub enum State {
    New,
    Authorized { bank_code: String },
    Captured { receipt: u32 },
}

impl Payment {
    pub fn new(cents: u64) -> Self {
        Payment { cents, state: State::New }
    }

    /// Every payment knows its amount.
    pub fn cents(&self) -> u64 {
        self.cents
    }

    /// Only for a new payment.
    pub fn authorize(&self, bank_code: &str) -> Payment {
        match self.state {
            State::New => Payment { cents: self.cents, state: State::Authorized { bank_code: bank_code.to_string() } },
            _ => panic!("only a new payment can be authorized"),
        }
    }

    /// The code from the bank. Only for an authorized payment.
    pub fn bank_code(&self) -> &str {
        match &self.state {
            State::Authorized { bank_code } => bank_code,
            _ => panic!("only an authorized payment has a code"),
        }
    }

    /// Only for an authorized payment.
    pub fn capture(&self, receipt: u32) -> Payment {
        match self.state {
            State::Authorized { .. } => Payment { cents: self.cents, state: State::Captured { receipt } },
            _ => panic!("only an authorized payment can be captured"),
        }
    }

    /// Only for an authorized payment. It is as good as new afterwards.
    pub fn cancel(&self) -> Payment {
        match self.state {
            State::Authorized { .. } => Payment::new(self.cents),
            _ => panic!("only an authorized payment can be cancelled"),
        }
    }

    /// Only for a captured payment.
    pub fn receipt(&self) -> u32 {
        match self.state {
            State::Captured { receipt } => receipt,
            _ => panic!("only a captured payment has a receipt"),
        }
    }
}
