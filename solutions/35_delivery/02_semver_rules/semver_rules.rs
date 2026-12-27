// semver_rules: What a version number promises (one possible solution)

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
pub const NEW_FUNCTION: Bump = Minor;
/// a wrong result was corrected, no signature has changed
pub const BUG_FIX: Bump = Patch;
/// a new variant in `pub enum Color { Red, Green }`
pub const NEW_VARIANT: Bump = Major; // their `match` is not complete any more
/// the same, but the enum had `#[non_exhaustive]` from the beginning
pub const NEW_VARIANT_NON_EXHAUSTIVE: Bump = Minor; // it forced everybody to write `_ =>`
/// a new public field in `pub struct Point { pub x: i32, pub y: i32 }`
pub const NEW_PUBLIC_FIELD: Bump = Major; // `Point { x: 1, y: 2 }` stops compiling
/// a new method without a body in a public trait that anybody can implement
pub const NEW_REQUIRED_METHOD: Bump = Major; // their impl lacks it. With a body: minor
/// a new private field of the type `Rc<str>` in `pub struct Client`, whose
/// other fields are private too. (What can't you do with an Rc?)
pub const NEW_PRIVATE_RC: Bump = Major; // Client was Send, now it is not

// Does this requirement in Cargo.toml accept that version?

/// "1.4.2" and 1.9.0
pub const REQ_1_4_2_TAKES_1_9_0: Option<bool> = Some(true);
/// "1.4.2" and 1.4.1
pub const REQ_1_4_2_TAKES_1_4_1: Option<bool> = Some(false); // older
/// "1.4.2" and 2.0.0
pub const REQ_1_4_2_TAKES_2_0_0: Option<bool> = Some(false);
/// "0.4.2" and 0.5.0
pub const REQ_0_4_2_TAKES_0_5_0: Option<bool> = Some(false); // for 0.x the second number is the breaking one
/// "0.4.2" and 0.4.9
pub const REQ_0_4_2_TAKES_0_4_9: Option<bool> = Some(true);
/// "1.4.2" and 1.5.0-beta.1
pub const REQ_1_4_2_TAKES_1_5_0_BETA: Option<bool> = Some(false); // test versions only if you name them
/// "=1.4.2" and 1.4.3
pub const REQ_EXACT_1_4_2_TAKES_1_4_3: Option<bool> = Some(false); // avoid `=` in libraries: two of them can block each other
