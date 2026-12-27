// This file is finished. It is the top of the crate.

pub mod audit;
mod visibility;

pub use visibility::Account;

/// Code that users of this crate must NOT be able to write. Each example has to
/// fail to compile. "Test compiled successfully, but it's marked `compile_fail`"
/// means that something is more visible than it should be.
#[cfg(doctest)]
pub mod users_must_not {
    /// ```compile_fail
    /// let mut account = visibility::Account::new();
    /// account.balance_cents = 1_000_000; // free money
    /// ```
    pub fn write_the_balance() {}

    /// ```compile_fail
    /// let mut account = visibility::Account::new();
    /// account.book(-500); // overdrawn, and nobody checked
    /// ```
    pub fn book_without_checks() {}

    /// ```compile_fail
    /// let account = visibility::Account::new();
    /// println!("{:?}", account.history());
    /// ```
    pub fn read_the_history() {}

    /// This one has to work.
    ///
    /// ```
    /// let mut account = visibility::Account::new();
    /// account.deposit(500);
    /// assert_eq!(account.balance(), 500);
    /// ```
    pub fn but_this_is_fine() {}
}
