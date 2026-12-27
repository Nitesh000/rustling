// macro_hygiene: Macros in other people's houses
//
// The variables of a macro are safe: a `let x` in a macro never meets an `x` of
// the caller. This is called hygiene. But it covers local variables only. Two
// things go wrong again and again in macros that others use:
//
// 1. An argument is CODE, not a value. If it appears twice in the replacement,
//    it runs twice.
// 2. Functions, types and traits are looked up where the macro is USED. The
//    caller may not have imported them, or may have something else with the same
//    name. `$crate::price::tax` always means `price::tax` of the crate that
//    defines the macro, and `::std::vec::Vec` is always the real `Vec`.
//
// YOUR TASK: these four macros work inside this crate, as long as the arguments
// are simple. Make them work for every caller. Leave the module `price` alone.
//
// Check it:  cargo run -- check macro_hygiene
// Stuck?     cargo run -- hint macro_hygiene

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
    ($a:expr, $b:expr) => {
        if $a > $b { $a } else { $b }
    };
}

/// A price including tax.
#[macro_export]
macro_rules! with_tax {
    ($cents:expr) => {
        $cents + price::tax($cents)
    };
}

/// Half the price.
#[macro_export]
macro_rules! half_price {
    ($cents:expr) => {
        $cents.reduced(50)
    };
}

/// A `Vec` of `String`s.
#[macro_export]
macro_rules! strings {
    ($($text:expr),* $(,)?) => {{
        let mut list: Vec<String> = Vec::new();
        $(list.push($text.to_string());)*
        list
    }};
}
