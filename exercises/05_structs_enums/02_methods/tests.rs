use methods::Thermostat;

#[test]
fn reading_does_not_use_it_up() {
    // Not `mut`: looking at a thermostat must be possible without changing it.
    let t = Thermostat::new("kitchen", 20);
    assert_eq!(t.target(), 20);
    assert_eq!(t.target(), 20, "reading twice gives the same answer");
    assert!(t.should_heat(19));
    assert!(!t.should_heat(20), "at the target temperature the heating is off");
}

#[test]
fn warmer_changes_the_thermostat_that_we_hold() {
    let mut t = Thermostat::new("kitchen", 20);
    t.warmer(3);
    t.warmer(1);
    assert_eq!(t.target(), 24, "20 + 3 + 1");
}

#[test]
fn warmer_stops_at_30() {
    let mut t = Thermostat::new("sauna", 28);
    t.warmer(10);
    assert_eq!(t.target(), 30);
}

#[test]
fn into_room_hands_over_the_name() {
    let t = Thermostat::new("kitchen", 20);
    let room: String = t.into_room();
    assert_eq!(room, "kitchen");
}
