use release_profile::{Table, Value, parse, setting};

fn file() -> Table {
    parse(include_str!("profile.toml"))
}

fn get(profile: &str, key: &str) -> Option<Value> {
    setting(&file(), profile, key)
}

/// Is this setting on? Cargo knows several spellings.
fn is(value: Option<Value>, words: &[&str]) -> bool {
    match value {
        Some(Value::Boolean(b)) => words.contains(&b.to_string().as_str()),
        Some(Value::Integer(i)) => words.contains(&i.to_string().as_str()),
        Some(Value::String(s)) => words.contains(&s.as_str()),
        _ => words.contains(&"default"),
    }
}

const FULL_DEBUG: &[&str] = &["true", "2", "full"];
const NOT_STRIPPED: &[&str] = &["false", "none", "default"];

#[test]
fn release_is_fast() {
    assert!(
        is(get("release", "opt-level"), &["3", "default"]),
        "\"s\" and \"z\" make a service slower"
    );
    assert!(is(get("release", "lto"), &["true", "fat", "thin"]), "optimize across crates with lto");
    assert!(is(get("release", "codegen-units"), &["1"]), "one codegen unit");
}

#[test]
fn release_is_safe_with_money() {
    assert!(
        is(get("release", "overflow-checks"), &["true"]),
        "in release, 4294967295 + 1 is 0 for a u32, without a word"
    );
}

#[test]
fn one_panic_does_not_end_the_service() {
    assert!(
        is(get("release", "panic"), &["unwind", "default"]),
        "\"abort\" ends all requests, not only the bad one"
    );
}

#[test]
fn errors_show_file_and_line() {
    let lines = ["true", "2", "full", "1", "limited", "line-tables-only"];
    assert!(
        is(get("release", "debug"), &lines),
        "a backtrace without line numbers helps little at 3 in the morning"
    );
    assert!(is(get("release", "strip"), NOT_STRIPPED), "`strip` removes what `debug` has added");
}

#[test]
fn profiling_measures_the_real_program() {
    assert!(
        is(get("profiling", "inherits"), &["release"]),
        "a slow debug build has other weak points than the real one"
    );
    assert!(is(get("profiling", "debug"), FULL_DEBUG), "full debug info");
    assert!(is(get("profiling", "strip"), NOT_STRIPPED));
    for key in ["opt-level", "lto", "codegen-units"] {
        assert_eq!(get("profiling", key), get("release", key), "{key} differs from release");
    }
}

#[test]
fn small_is_small() {
    assert!(
        is(get("small", "inherits"), &["release"]),
        "every profile of your own needs `inherits`"
    );
    assert!(is(get("small", "opt-level"), &["z"]));
    assert!(is(get("small", "lto"), &["true", "fat", "thin"]));
    assert!(
        is(get("small", "strip"), &["true", "symbols"]),
        "names of functions take a lot of space"
    );
    assert!(
        is(get("small", "debug"), &["false", "0", "none", "default"]),
        "it still inherits the debug info of release"
    );
    assert!(is(get("small", "panic"), &["abort"]), "without unwinding, all code for it can go");
    assert!(is(get("small", "overflow-checks"), &["true"]), "it handles money too");
}

#[test]
fn dependencies_are_fast_in_dev() {
    let file = file();
    let dev = file["profile"].get("dev").expect("a [profile.dev...] part");
    let level =
        dev.get("package").and_then(|p| p.get("*")).and_then(|p| p.get("opt-level")).cloned();
    assert!(is(level, &["3"]), "[profile.dev.package.\"*\"] is for all dependencies");
    assert!(
        is(dev.get("opt-level").cloned(), &["0", "default"]),
        "our own code stays quick to compile"
    );
}
