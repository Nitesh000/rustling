// vending_machine: Vending machine (one possible solution)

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
        match self {
            Coin::Ten => 10,
            Coin::Twenty => 20,
            Coin::Fifty => 50,
            Coin::Euro => 100,
        }
    }
}

impl VendingMachine {
    pub fn new(slots: Vec<Slot>) -> VendingMachine {
        VendingMachine { slots, credit: 0 }
    }

    /// Adds a coin and returns the new credit in cents.
    pub fn insert(&mut self, coin: Coin) -> u32 {
        self.credit += coin.cents();
        self.credit
    }

    /// Somebody pressed the button of a slot. The first slot has the number 0.
    ///
    /// - An empty slot is `SoldOut`, no matter how much money was inserted.
    /// - Only a sale changes the machine: one product less, and the credit
    ///   goes back to 0 because the rest is paid out as change.
    /// - In all other cases the credit stays, so that the customer can choose
    ///   something else.
    pub fn press(&mut self, slot: usize) -> Outcome {
        // All checks come first and leave early. Nothing changes before we
        // know that the sale happens.
        let Some(slot) = self.slots.get_mut(slot) else {
            return Outcome::NoSuchSlot;
        };
        if slot.left == 0 {
            return Outcome::SoldOut;
        }
        if self.credit < slot.price {
            return Outcome::PayMore { missing: slot.price - self.credit };
        }
        slot.left -= 1;
        let change = self.credit - slot.price;
        self.credit = 0;
        Outcome::Sold { product: slot.product.clone(), change }
    }

    /// Gives the money back. None if nothing was inserted.
    pub fn cancel(&mut self) -> Option<u32> {
        if self.credit == 0 {
            return None;
        }
        let back = self.credit;
        self.credit = 0;
        Some(back)
    }
}
