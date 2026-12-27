// semver_rules: What a version number promises
//
// `cargo update` installs new versions of your dependencies without asking.
// That only works because of a promise, called semantic versioning. In
// MAJOR.MINOR.PATCH, a new
//
//     PATCH  repairs something,
//     MINOR  adds something, and all old code still compiles,
//     MAJOR  may break the code of others.
//
// For 0.x versions everything moves one place to the left: 0.4 -> 0.5 is the
// breaking step.
//
// A dependency `foo = "1.4.2"` in Cargo.toml means "1.4.2 or newer, but nothing
// that may break me". It does not mean "exactly 1.4.2".
//
// YOUR TASK: predict. In the first part, think about a stranger who uses your
// library in every way that the compiler allows. Would their code still
// compile?
//
// Check it:  cargo run -- check semver_rules
// Stuck?     cargo run -- hint semver_rules

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bump {
    Major,
    Minor,
    Patch,
    /// Not answered yet
    Unknown,
}
use Bump::*;

// Your library is at 1.4.2. What is the smallest step that is allowed for:

/// a new public function
pub const NEW_FUNCTION: Bump = Unknown;
/// a wrong result was corrected, no signature has changed
pub const BUG_FIX: Bump = Unknown;
/// a new variant in `pub enum Color { Red, Green }`
pub const NEW_VARIANT: Bump = Unknown;
/// the same, but the enum had `#[non_exhaustive]` from the beginning
pub const NEW_VARIANT_NON_EXHAUSTIVE: Bump = Unknown;
/// a new public field in `pub struct Point { pub x: i32, pub y: i32 }`
pub const NEW_PUBLIC_FIELD: Bump = Unknown;
/// a new method without a body in a public trait that anybody can implement
pub const NEW_REQUIRED_METHOD: Bump = Unknown;
/// a new private field of the type `Rc<str>` in `pub struct Client`, whose
/// other fields are private too. (What can't you do with an Rc?)
pub const NEW_PRIVATE_RC: Bump = Unknown;

// Does this requirement in Cargo.toml accept that version?

/// "1.4.2" and 1.9.0
pub const REQ_1_4_2_TAKES_1_9_0: Option<bool> = None;
/// "1.4.2" and 1.4.1
pub const REQ_1_4_2_TAKES_1_4_1: Option<bool> = None;
/// "1.4.2" and 2.0.0
pub const REQ_1_4_2_TAKES_2_0_0: Option<bool> = None;
/// "0.4.2" and 0.5.0
pub const REQ_0_4_2_TAKES_0_5_0: Option<bool> = None;
/// "0.4.2" and 0.4.9
pub const REQ_0_4_2_TAKES_0_4_9: Option<bool> = None;
/// "1.4.2" and 1.5.0-beta.1
pub const REQ_1_4_2_TAKES_1_5_0_BETA: Option<bool> = None;
/// "=1.4.2" and 1.4.3
pub const REQ_EXACT_1_4_2_TAKES_1_4_3: Option<bool> = None;
