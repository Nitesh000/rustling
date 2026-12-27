// macro_repetition: Again and again (one possible solution)

/// `map! { "a" => 1, "b" => 2 }` creates a `HashMap`.
#[macro_export]
macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {
        std::collections::HashMap::from([$(($key, $value)),*])
    };
}

/// Creates an enum with a text for each variant.
#[macro_export]
macro_rules! text_enum {
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident {
            $($variant:ident => $text:literal),+ $(,)?
        }
    ) => {
        $(#[$attr])*
        $vis enum $name {
            $($variant),+
        }

        // A small enum in a program doesn't always use all of these.
        #[allow(dead_code)]
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}
