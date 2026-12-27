use std::time::{Duration, Instant};

use argon2::{Algorithm, Argon2, Params, Version};
use password_hashing::{Login, Passwords};

/// `memory` in KiB. Far too cheap for real passwords, but quick in a debug build.
fn with_cost(memory: u32, rounds: u32) -> Passwords {
    let params = Params::new(memory, rounds, 1, None).unwrap();
    Passwords::new(Argon2::new(Algorithm::Argon2id, Version::V0x13, params)).unwrap()
}

#[test]
fn the_stored_text_is_an_argon2_hash() {
    let passwords = with_cost(64, 1);
    let stored = passwords.hash("correct horse").unwrap();
    assert!(stored.starts_with("$argon2id$v=19$m=64,t=1,p=1$"), "got {stored}");
    assert!(!stored.contains("horse"), "the password itself must not be stored");
    assert_ne!(
        stored,
        passwords.hash("correct horse").unwrap(),
        "each hash needs a new random salt"
    );
}

#[test]
fn only_the_right_password_matches() {
    let passwords = with_cost(64, 1);
    let stored = passwords.hash("correct horse").unwrap();
    assert_eq!(passwords.matches("correct horse", &stored), Ok(true));
    assert_eq!(
        passwords.matches("Correct horse", &stored),
        Ok(false),
        "wrong is not an error, it happens every day"
    );
    assert_eq!(passwords.matches("", &stored), Ok(false));
    assert!(
        passwords.matches("x", "plain text?!").is_err(),
        "a broken hash in the database must not look like a typo"
    );
}

#[test]
fn login_says_yes_or_no() {
    let passwords = with_cost(64, 1);
    let stored = passwords.hash("correct horse").unwrap();
    assert_eq!(
        passwords.login(Some(&stored), "correct horse"),
        Ok(Login::Welcome { new_hash: None })
    );
    assert_eq!(passwords.login(Some(&stored), "wrong"), Ok(Login::Denied));
    assert_eq!(passwords.login(None, "wrong"), Ok(Login::Denied));
    assert_eq!(
        passwords.login(None, "nobody has this password"),
        Ok(Login::Denied),
        "a user who doesn't exist can't log in, not even with the dummy's password"
    );
}

#[test]
fn a_login_upgrades_old_hashes() {
    let today = with_cost(128, 2);
    for (memory, rounds) in [(64, 2), (128, 1), (256, 1)] {
        let old = with_cost(memory, rounds).hash("correct horse").unwrap();
        assert_eq!(
            today.is_outdated(&old),
            Ok(true),
            "m={memory}, t={rounds} is weaker than m=128, t=2"
        );
        assert_eq!(
            today.login(Some(&old), "wrong"),
            Ok(Login::Denied),
            "never store a hash of a wrong password"
        );
        let Ok(Login::Welcome { new_hash: Some(new) }) = today.login(Some(&old), "correct horse")
        else {
            panic!("an old hash still lets the user in, and comes with a new hash");
        };
        assert!(new.contains("m=128,t=2"), "the new hash has today's cost, got {new}");
        assert_eq!(today.matches("correct horse", &new), Ok(true));
    }
    let stronger = with_cost(256, 2).hash("x").unwrap();
    assert_eq!(today.is_outdated(&stronger), Ok(false), "never replace a hash by a weaker one");
}

#[test]
fn unknown_names_take_as_long_as_wrong_passwords() {
    let passwords = with_cost(1024, 3);
    let stored = passwords.hash("correct horse").unwrap();
    let time = |stored: Option<&str>| -> Duration {
        let once = || {
            let start = Instant::now();
            passwords.login(stored, "wrong").unwrap();
            start.elapsed()
        };
        (0..3).map(|_| once()).min().unwrap()
    };
    let (known, unknown) = (time(Some(&stored)), time(None));
    // Without the work it would be about 10000 times faster, so 10 is generous.
    assert!(
        unknown * 10 > known,
        "known user {known:?}, unknown user {unknown:?}: this tells who has an account"
    );
}
