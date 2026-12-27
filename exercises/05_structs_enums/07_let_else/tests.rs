use let_else::{Door, is_passable, parse_door, unlock};

#[test]
fn only_locked_doors_stop_you() {
    assert!(is_passable(&Door::Open));
    assert!(is_passable(&Door::Closed), "a closed door is not locked, you can open it");
    assert!(!is_passable(&Door::Locked { pin: 1 }));
}

#[test]
fn the_right_pin_opens() {
    assert!(matches!(unlock(Door::Locked { pin: 1234 }, 1234), Door::Open));
}

#[test]
fn the_wrong_pin_changes_nothing() {
    let door = unlock(Door::Locked { pin: 1234 }, 1111);
    assert!(matches!(door, Door::Locked { pin: 1234 }), "still locked with the same pin, but got {door:?}");
}

#[test]
fn other_doors_ignore_the_pin() {
    assert!(matches!(unlock(Door::Closed, 0), Door::Closed), "a closed door stays closed");
    assert!(matches!(unlock(Door::Open, 0), Door::Open));
}

#[test]
fn reads_name_and_pin() {
    assert_eq!(parse_door("front door=1234"), Some(("front door", 1234)));
    assert_eq!(parse_door("cellar=0"), Some(("cellar", 0)));
}

#[test]
fn refuses_broken_lines() {
    for line in ["front door", "", "=1234", "cellar=", "cellar=abc", "cellar=12=34", "cellar=-1"] {
        assert_eq!(parse_door(line), None, "parse_door({line:?})");
    }
}
