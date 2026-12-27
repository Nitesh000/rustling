// This file is finished. It runs with several combinations of features.

#[test]
fn plain_text() {
    let line = logline::plain("error", "disk full");
    if cfg!(feature = "color") {
        assert_eq!(line, "\x1b[31merror\x1b[0m: disk full", "the feature `color` is on");
    } else {
        assert_eq!(line, "error: disk full", "the feature `color` is off");
    }
}

#[cfg(feature = "json")]
#[test]
fn json_text() {
    assert_eq!(logline::json("info", "a \"b\""), r#"{"level":"info","message":"a \"b\""}"#);
}
