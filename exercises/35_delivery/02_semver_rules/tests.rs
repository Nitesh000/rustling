use semver_rules::Bump::*;
use semver_rules::*;

#[track_caller]
fn bump(what: &str, guess: Bump, real: Bump, question: &str) {
    assert!(guess != Unknown, "{what}: no answer yet");
    assert!(guess == real, "{what}: you said {guess:?}. {question}");
}

#[test]
fn small_steps() {
    bump(
        "NEW_FUNCTION",
        NEW_FUNCTION,
        Minor,
        "Does something new appear? Does old code still compile?",
    );
    bump("BUG_FIX", BUG_FIX, Patch, "Is there anything new to use?");
}

#[test]
fn enums() {
    bump(
        "NEW_VARIANT",
        NEW_VARIANT,
        Major,
        "What happens to `match color { Red => .., Green => .. }`?",
    );
    let question = "Users of a #[non_exhaustive] enum have to write a `_ =>` arm.";
    bump("NEW_VARIANT_NON_EXHAUSTIVE", NEW_VARIANT_NON_EXHAUSTIVE, Minor, question);
}

#[test]
fn structs_and_traits() {
    bump("NEW_PUBLIC_FIELD", NEW_PUBLIC_FIELD, Major, "What happens to `Point { x: 1, y: 2 }`?");
    bump(
        "NEW_REQUIRED_METHOD",
        NEW_REQUIRED_METHOD,
        Major,
        "What happens to `impl YourTrait for Mine`?",
    );
    bump(
        "NEW_PRIVATE_RC",
        NEW_PRIVATE_RC,
        Major,
        "What happens to `thread::spawn(move || client.send())`?",
    );
}

/// The crate `semver` is what Cargo itself uses.
#[track_caller]
fn accepts(requirement: &str, version: &str, guess: Option<bool>) {
    let guess = guess.unwrap_or_else(|| panic!("{requirement:?} and {version}: no answer yet"));
    let requirement = semver::VersionReq::parse(requirement).unwrap();
    let real = requirement.matches(&version.parse().unwrap());
    assert!(guess == real, "Cargo's own code disagrees about {requirement} and {version}");
}

#[test]
fn requirements_from_one() {
    accepts("1.4.2", "1.9.0", REQ_1_4_2_TAKES_1_9_0);
    accepts("1.4.2", "1.4.1", REQ_1_4_2_TAKES_1_4_1);
    accepts("1.4.2", "2.0.0", REQ_1_4_2_TAKES_2_0_0);
}

#[test]
fn requirements_below_one() {
    accepts("0.4.2", "0.5.0", REQ_0_4_2_TAKES_0_5_0);
    accepts("0.4.2", "0.4.9", REQ_0_4_2_TAKES_0_4_9);
}

#[test]
fn special_requirements() {
    accepts("1.4.2", "1.5.0-beta.1", REQ_1_4_2_TAKES_1_5_0_BETA);
    accepts("=1.4.2", "1.4.3", REQ_EXACT_1_4_2_TAKES_1_4_3);
}
