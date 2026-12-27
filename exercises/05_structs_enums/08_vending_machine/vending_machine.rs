// vending_machine: Vending machine
//
// Time to put structs, enums, options and patterns together.
//
// The machine sells what is in its slots. People insert coins, press the
// number of a slot, and get a product and their change. This is what makes it
// more than a calculator: at every step something can be wrong, and then the
// machine must not keep the money or lose a product.
//
// `Outcome` lists everything that can happen after pressing a button. The
// caller (the display of the machine) can't forget a case.
//
//     self.slots.get_mut(2)     // Option<&mut Slot>, None if there is no slot 2
//
// YOUR TASK: write the four methods. Read the comments carefully, they are the
// specification.
//
// Check it:  cargo run -- check vending_machine
// Stuck?     cargo run -- hint vending_machine

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coin {
    Ten,
    Twenty,
    Fifty,
    Euro,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub product: String,
    /// In cents.
    pub price: u32,
    pub left: u32,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Here is your product. `change` is in cents.
    Sold { product: String, change: u32 },
    /// Not enough money yet.
    PayMore { missing: u32 },
    SoldOut,
    NoSuchSlot,
}

pub struct VendingMachine {
    slots: Vec<Slot>,
    /// What the current customer has inserted, in cents.
    credit: u32,
}

impl Coin {
    /// The value in cents.
    pub fn cents(self) -> u32 {
        // TODO
        todo!("how much is {self:?}?")
    }
}

impl VendingMachine {
    pub fn new(slots: Vec<Slot>) -> VendingMachine {
        VendingMachine { slots, credit: 0 }
    }

    /// Adds a coin and returns the new credit in cents.
    pub fn insert(&mut self, coin: Coin) -> u32 {
        // TODO
        todo!("insert {coin:?}")
    }

    /// Somebody pressed the button of a slot. The first slot has the number 0.
    ///
    /// - An empty slot is `SoldOut`, no matter how much money was inserted.
    /// - Only a sale changes the machine: one product less, and the credit
    ///   goes back to 0 because the rest is paid out as change.
    /// - In all other cases the credit stays, so that the customer can choose
    ///   something else.
    pub fn press(&mut self, slot: usize) -> Outcome {
        // TODO
        todo!("press {slot} with {} products and {} cents", self.slots.len(), self.credit)
    }

    /// Gives the money back. None if nothing was inserted.
    pub fn cancel(&mut self) -> Option<u32> {
        // TODO
        todo!("give back {}", self.credit)
    }
}
