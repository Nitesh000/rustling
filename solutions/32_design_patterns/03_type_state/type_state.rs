// type_state: What must not happen doesn't compile (one possible solution)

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
// No `Clone`: with a copy of an authorized payment, somebody could pay twice.
#[derive(Debug)]
pub struct Payment<State> {
    cents: u64,
    state: State,
}

// Every state holds exactly the data that exists in it.
#[derive(Debug)]
pub struct New;

#[derive(Debug)]
pub struct Authorized {
    bank_code: String,
}

#[derive(Debug)]
pub struct Captured {
    receipt: u32,
}

/// What every state can do.
impl<State> Payment<State> {
    /// Every payment knows its amount.
    pub fn cents(&self) -> u64 {
        self.cents
    }
}

impl Payment<New> {
    pub fn new(cents: u64) -> Self {
        Payment { cents, state: New }
    }

    pub fn authorize(self, bank_code: &str) -> Payment<Authorized> {
        Payment { cents: self.cents, state: Authorized { bank_code: bank_code.to_string() } }
    }
}

impl Payment<Authorized> {
    /// The code from the bank.
    pub fn bank_code(&self) -> &str {
        &self.state.bank_code
    }

    pub fn capture(self, receipt: u32) -> Payment<Captured> {
        Payment { cents: self.cents, state: Captured { receipt } }
    }

    /// It is as good as new afterwards.
    pub fn cancel(self) -> Payment<New> {
        Payment::new(self.cents)
    }
}

impl Payment<Captured> {
    // No `match` and no `panic!`: a captured payment always has a receipt.
    pub fn receipt(&self) -> u32 {
        self.state.receipt
    }
}
