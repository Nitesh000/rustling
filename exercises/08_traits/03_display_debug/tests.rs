use display_debug::{Login, Money};

#[test]
fn money_has_two_digits_after_the_point() {
    assert_eq!(Money(1234).to_string(), "$12.34");
    assert_eq!(Money(5).to_string(), "$0.05", "5 cents are not 50 cents");
    assert_eq!(Money(0).to_string(), "$0.00");
}

#[test]
fn negative_money_has_one_minus_in_front() {
    assert_eq!(Money(-1234).to_string(), "-$12.34");
    assert_eq!(Money(-5).to_string(), "-$0.05", "a debt of 5 cents is still a debt");
    assert_eq!(Money(i64::MIN).to_string(), "-$92233720368547758.08", "the smallest i64 has no positive partner");
}

#[test]
fn money_lines_up_in_a_table() {
    assert_eq!(format!("[{:>10}]", Money(1234)), "[    $12.34]", "`write!` ignores the width that the caller asked for");
    assert_eq!(format!("[{:<8}]", Money(-5)), "[-$0.05  ]");
}

fn login() -> Login {
    Login { user: "ada \"the first\"".to_string(), password: "engine1843".to_string() }
}

#[test]
fn debug_hides_the_password() {
    let text = format!("{:?}", login());
    assert!(!text.contains("engine1843"), "the password ended up in the log: {text}");
    assert_eq!(text, r#"Login { user: "ada \"the first\"", password: "***" }"#);
}

#[test]
fn pretty_debug_uses_several_lines() {
    let text = format!("{:#?}", login());
    assert!(!text.contains("engine1843"), "the password ended up in the log: {text}");
    assert_eq!(text.lines().count(), 4, "`{{:#?}}` puts every field on its own line. `f.debug_struct` does that for you:\n{text}");
    assert!(login().is_correct("engine1843"));
}
