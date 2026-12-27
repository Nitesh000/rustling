// macro_basics: Code that writes code (one possible solution)

/// A readable `Duration`: `span!(10 s)`, `span!(5 min)`, `span!(2 h)`.
#[macro_export]
macro_rules! span {
    ($n:literal s) => {
        std::time::Duration::from_secs($n)
    };
    ($n:literal min) => {
        std::time::Duration::from_secs($n * 60)
    };
    ($n:literal h) => {
        std::time::Duration::from_secs($n * 3600)
    };
}

/// Leaves the current function with an `Err(String)` if the condition is false.
#[macro_export]
macro_rules! ensure {
    // The short form uses the long one, so there is one place with the logic.
    // `"{}"` is needed: a condition may contain braces.
    ($cond:expr) => {
        $crate::ensure!($cond, "check failed: {}", stringify!($cond))
    };
    ($cond:expr, $($text:tt)+) => {
        // `$cond` is one unit here, so `!` applies to all of `a || b`.
        if !$cond {
            return Err(format!($($text)+));
        }
    };
}
