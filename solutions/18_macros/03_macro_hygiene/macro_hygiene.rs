// macro_hygiene: Macros in other people's houses (one possible solution)

pub mod price {
    /// 19 percent, rounded down.
    pub fn tax(cents: u32) -> u32 {
        cents * 19 / 100
    }

    pub trait Discount {
        /// The price without `percent` percent.
        fn reduced(self, percent: u32) -> u32;
    }

    impl Discount for u32 {
        fn reduced(self, percent: u32) -> u32 {
            self - self * percent / 100
        }
    }
}

/// The larger of two values.
#[macro_export]
macro_rules! larger {
    // The outer braces belong to the macro, the inner ones make a block. The
    // `let` lives in there, and hygiene keeps `a` and `b` away from the caller.
    ($a:expr, $b:expr) => {{
        let (a, b) = ($a, $b);
        if a > b { a } else { b }
    }};
}

/// A price including tax.
#[macro_export]
macro_rules! with_tax {
    ($cents:expr) => {{
        let cents = $cents;
        cents + $crate::price::tax(cents)
    }};
}

/// Half the price.
#[macro_export]
macro_rules! half_price {
    // `value.reduced()` needs the trait in scope. The full path doesn't.
    ($cents:expr) => {
        $crate::price::Discount::reduced($cents, 50)
    };
}

/// A `Vec` of `String`s.
#[macro_export]
macro_rules! strings {
    ($($text:expr),* $(,)?) => {{
        // The leading `::` means: a crate called std, not a module of the caller.
        let mut list: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        $(list.push(::std::string::ToString::to_string(&$text));)*
        list
    }};
}
