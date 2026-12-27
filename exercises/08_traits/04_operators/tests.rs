use operators::{Vec2, advance, middle};

fn v(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

#[test]
fn minus_keeps_the_order() {
    assert_eq!(v(5.0, 1.0) - v(2.0, 4.0), v(3.0, -3.0));
}

#[test]
fn numbers_scale_from_both_sides() {
    assert_eq!(v(1.0, -2.0) * 4.0, v(4.0, -8.0));
    assert_eq!(4.0 * v(1.0, -2.0), v(4.0, -8.0));
}

#[test]
fn plus_assign_changes_the_left_side() {
    let mut a = v(1.0, 2.0);
    a += v(10.0, 20.0);
    a += v(0.5, 0.5);
    assert_eq!(a, v(11.5, 22.5));
}

#[test]
fn a_vector_can_be_used_twice() {
    let a = v(1.0, 2.0);
    assert_eq!(a + a, v(2.0, 4.0), "two numbers are cheap to copy, so using `a` should not move it");
}

#[test]
fn the_game_works() {
    let (position, velocity) = advance(v(0.0, 100.0), v(4.0, 0.0), v(0.0, -10.0), 0.5);
    assert_eq!(velocity, v(4.0, -5.0));
    assert_eq!(position, v(2.0, 97.5));
    assert_eq!(middle(v(0.0, 0.0), v(4.0, 10.0)), v(2.0, 5.0));
}
