// conversions: From, TryFrom and AsRef
//
// The standard library has traits for conversions, and other code uses them:
//
//     From       always works:      let s = String::from("hi");
//     TryFrom    can fail:          let n = u8::try_from(300);   // Err
//     AsRef      a cheap look:      a `String` can show itself as a `&str`
//
// If you write `From`, you get `into()` for free. `TryFrom` gives you
// `try_into()` in the same way. So never write `Into` yourself.
//
// YOUR TASK: write the three conversions and `count_valid`.
//
// Check it:  cargo run -- check conversions
// Stuck?     cargo run -- hint conversions

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorError {
    /// There is no # at the start.
    MissingHash,
    /// After the # there are not exactly 6 hexadecimal digits (0-9, a-f, A-F).
    BadDigits,
}

/// (red, green, blue)
impl From<(u8, u8, u8)> for Rgb {
    fn from(parts: (u8, u8, u8)) -> Rgb {
        todo!("make a color from {parts:?}")
    }
}

/// "#ff8000", as on web pages.
impl TryFrom<&str> for Rgb {
    type Error = ColorError;

    fn try_from(text: &str) -> Result<Rgb, ColorError> {
        // Useful: u8::from_str_radix("ff", 16) is Ok(255)
        todo!("read {text:?}")
    }
}

/// 0xff8000: one number, two hexadecimal digits for each part.
impl From<Rgb> for u32 {
    fn from(color: Rgb) -> u32 {
        todo!("pack {color:?} into one number")
    }
}

/// Counts the texts that are valid colors like "#ff8000".
// TODO: this takes only a list of `String`. Accept a list of `&str` as well.
pub fn count_valid(texts: &[String]) -> usize {
    todo!("check {} texts", texts.len())
}
