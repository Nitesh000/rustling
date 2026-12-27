// conversions: From, TryFrom and AsRef (one possible solution)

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
    fn from((red, green, blue): (u8, u8, u8)) -> Rgb {
        Rgb { red, green, blue }
    }
}

/// "#ff8000", as on web pages.
impl TryFrom<&str> for Rgb {
    type Error = ColorError;

    fn try_from(text: &str) -> Result<Rgb, ColorError> {
        let digits = text.strip_prefix('#').ok_or(ColorError::MissingHash)?;
        // Checking everything first makes the slices below safe: only ASCII is
        // left, so every character is one byte. It also refuses "+f".
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ColorError::BadDigits);
        }
        Ok(Rgb {
            red: hex_byte(&digits[0..2])?,
            green: hex_byte(&digits[2..4])?,
            blue: hex_byte(&digits[4..6])?,
        })
    }
}

fn hex_byte(digits: &str) -> Result<u8, ColorError> {
    u8::from_str_radix(digits, 16).or(Err(ColorError::BadDigits))
}

/// 0xff8000: one number, two hexadecimal digits for each part.
impl From<Rgb> for u32 {
    fn from(color: Rgb) -> u32 {
        // `u32::from` instead of `as`: it only compiles if nothing can be lost.
        // The first byte is the most significant one. It is always 0 here.
        u32::from_be_bytes([0, color.red, color.green, color.blue])
    }
}

/// Counts the texts that are valid colors like "#ff8000".
pub fn count_valid(texts: &[impl AsRef<str>]) -> usize {
    let mut count = 0;
    for text in texts {
        if Rgb::try_from(text.as_ref()).is_ok() {
            count += 1;
        }
    }
    count
}
