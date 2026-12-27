use conversions::{ColorError, Rgb, count_valid};

const ORANGE: Rgb = Rgb { red: 255, green: 128, blue: 0 };

#[test]
fn a_tuple_becomes_a_color() {
    assert_eq!(Rgb::from((255, 128, 0)), ORANGE);
    let color: Rgb = (1, 2, 3).into();
    assert_eq!(color, Rgb { red: 1, green: 2, blue: 3 }, "`into` comes for free with `From`");
}

#[test]
fn a_color_becomes_a_number() {
    assert_eq!(u32::from(ORANGE), 0xff8000);
    assert_eq!(u32::from(Rgb { red: 1, green: 2, blue: 3 }), 0x010203);
}

#[test]
fn good_text_becomes_a_color() {
    assert_eq!(Rgb::try_from("#ff8000"), Ok(ORANGE));
    assert_eq!(Rgb::try_from("#FF8000"), Ok(ORANGE), "upper case digits are fine");
    let color: Result<Rgb, ColorError> = "#010203".try_into();
    assert_eq!(color, Ok(Rgb { red: 1, green: 2, blue: 3 }));
}

#[test]
fn bad_text_becomes_an_error_and_never_a_panic() {
    assert_eq!(Rgb::try_from("ff8000"), Err(ColorError::MissingHash));
    assert_eq!(Rgb::try_from(""), Err(ColorError::MissingHash));
    for text in ["#", "#fff", "#ff80000", "#gg0000", "#ff 000"] {
        assert_eq!(Rgb::try_from(text), Err(ColorError::BadDigits), "{text:?}");
    }
    assert_eq!(Rgb::try_from("#aéaéa"), Err(ColorError::BadDigits), "`é` takes 2 bytes, so cutting by position can hit its middle");
    assert_eq!(Rgb::try_from("#+f+f+f"), Err(ColorError::BadDigits), "from_str_radix also accepts a sign, but a color has no sign");
}

#[test]
fn count_valid_takes_every_kind_of_text() {
    assert_eq!(count_valid(&["#000000", "red", "#ffffff"]), 2, "a list of &str");
    assert_eq!(count_valid(&["#000000".to_string(), "blue".to_string()]), 1, "a list of String");
    let empty: [&str; 0] = [];
    assert_eq!(count_valid(&empty), 0);
}
