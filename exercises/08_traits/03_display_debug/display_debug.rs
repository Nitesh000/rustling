// display_debug: Text for people, text for programmers
//
// `{}` uses the trait `Display`: text for users, and you write it yourself.
// `{:?}` uses the trait `Debug`: text for logs, and `#[derive(Debug)]` can
// write it for you. Both have one method that writes into a formatter:
//
//     impl fmt::Display for Meters {
//         fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//             write!(f, "{} m", self.0)
//         }
//     }
//
// The derived Debug prints every field. That is a problem for passwords: many
// companies had to say sorry because their log files contained them.
//
// YOUR TASK: write the two `fmt` functions.
//
// Check it:  cargo run -- check display_debug
// Stuck?     cargo run -- hint display_debug

use std::fmt;

/// An amount in cents. It can be negative.
///
/// It is shown like this: 1234 is "$12.34", 5 is "$0.05", -5 is "-$0.05".
/// In a table people write `{:>10}` to fill it up to 10 characters.
pub struct Money(pub i64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO
        write!(f, "${}.{}", self.0 / 100, self.0 % 100)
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
        // TODO
        todo!("write {} into {f:?}", self.user)
    }
}
