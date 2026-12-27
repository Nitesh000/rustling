// display_debug: Text for people, text for programmers (one possible solution)

use std::fmt;

/// An amount in cents. It can be negative.
///
/// It is shown like this: 1234 is "$12.34", 5 is "$0.05", -5 is "-$0.05".
/// In a table people write `{:>10}` to fill it up to 10 characters.
pub struct Money(pub i64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // -5 / 100 is 0, and 0 has no sign. So we handle the sign ourselves.
        let sign = if self.0 < 0 { "-" } else { "" };
        // `abs()` would overflow for i64::MIN. The result fits into a u64.
        let cents = self.0.unsigned_abs();
        let text = format!("{sign}${}.{:02}", cents / 100, cents % 100);
        // `pad` respects the width and the alignment of `{:>10}`.
        f.pad(&text)
    }
}

/// Debug shows the user, but never the password:
/// `Login { user: "ada", password: "***" }`
pub struct Login {
    pub user: String,
    pub password: String,
}

impl Login {
    pub fn is_correct(&self, password: &str) -> bool {
        self.password == password
    }
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // The same helper that the derived version uses. It adds the quotes
        // and supports `{:#?}`.
        f.debug_struct("Login")
            .field("user", &self.user)
            .field("password", &"***")
            .finish()
    }
}
