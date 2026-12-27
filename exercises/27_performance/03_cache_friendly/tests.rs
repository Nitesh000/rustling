use cache_friendly::{Army, Probe, Unit};

fn unit(n: u32, health: u32) -> Unit {
    Unit { health, x: n as f32, y: -(n as f32), portrait: [n as u8; 64] }
}

fn army(healths: &[u32]) -> Army {
    let mut army = Army::default();
    for (n, &health) in healths.iter().enumerate() {
        army.push(unit(n as u32, health));
    }
    army
}

#[test]
fn units_come_back_as_they_went_in() {
    let army = army(&[5, 0, 7]);
    assert_eq!(army.len(), 3);
    assert_eq!(army.get(2), Some(unit(2, 7)));
    assert_eq!(army.get(3), None);
    assert!(Army::default().is_empty());
}

#[test]
fn damage_stops_at_zero() {
    let mut army = army(&[5, 0, 7]);
    let mut probe = Probe::default();
    army.damage_all(5, &mut probe);
    assert_eq!(army.get(0), Some(unit(0, 0)));
    assert_eq!(army.get(1), Some(unit(1, 0)));
    assert_eq!(army.get(2), Some(unit(2, 2)));
    assert_eq!(army.alive(&mut probe), 1);
}

#[test]
fn removing_keeps_all_fields_together() {
    let mut army = army(&[0, 3, 0, 0, 4, 5, 0]);
    army.remove_dead();
    assert_eq!(army.len(), 3);
    let left: Vec<Unit> = (0..3).filter_map(|n| army.get(n)).collect();
    assert_eq!(left, [unit(1, 3), unit(4, 4), unit(5, 5)], "every field must still belong to its own unit");
}

#[test]
fn loops_over_health_fetch_few_blocks() {
    const N: usize = 10_000;
    let mut army = army(&vec![9; N]);
    let mut probe = Probe::default();
    army.damage_all(1, &mut probe);
    assert_eq!(probe.reads, N, "read every health once through the probe");
    assert!(probe.misses <= N / 10, "damage_all: {} slow fetches for {N} values. 16 health values fit into one block, if nothing lies between them", probe.misses);

    let mut probe = Probe::default();
    assert_eq!(army.alive(&mut probe), N);
    assert_eq!(probe.reads, N, "read every health once through the probe");
    assert!(probe.misses <= N / 10, "alive: {} slow fetches for {N} values", probe.misses);
}
