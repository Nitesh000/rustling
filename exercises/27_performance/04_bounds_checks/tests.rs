use bounds_checks::{Samples, dot, max_jump, stereo_to_mono};

#[test]
fn dot_multiplies_in_pairs() {
    assert_eq!(dot(&Samples::new(&[1, 2, 3]), &Samples::new(&[4, 5, 6])), 32);
    assert_eq!(dot(&Samples::new(&[]), &Samples::new(&[])), 0);
    let big = [i32::MAX, i32::MIN];
    assert_eq!(dot(&Samples::new(&big), &Samples::new(&[2, 2])), -2, "calculate in i64, not in i32");
}

#[test]
#[should_panic(expected = "same length")]
fn dot_refuses_a_longer_right_side() {
    dot(&Samples::new(&[1, 2]), &Samples::new(&[1, 2, 3]));
}

#[test]
#[should_panic(expected = "same length")]
fn dot_refuses_a_shorter_right_side() {
    dot(&Samples::new(&[1, 2, 3]), &Samples::new(&[1, 2]));
}

#[test]
fn max_jump_compares_neighbours() {
    assert_eq!(max_jump(&Samples::new(&[1, 5, -3, -2])), 8);
    assert_eq!(max_jump(&Samples::new(&[1, 2, 9])), 7, "the last pair counts too");
    assert_eq!(max_jump(&Samples::new(&[5])), 0);
    assert_eq!(max_jump(&Samples::new(&[])), 0);
    assert_eq!(max_jump(&Samples::new(&[i32::MIN, i32::MAX])), u32::MAX);
}

#[test]
fn stereo_becomes_mono() {
    assert_eq!(stereo_to_mono(&Samples::new(&[2, 4, 10, 20])), [3, 15]);
    assert_eq!(stereo_to_mono(&Samples::new(&[2, 4, 10])), [3], "a single sample at the end is dropped");
    assert_eq!(stereo_to_mono(&Samples::new(&[])), [] as [i32; 0]);
    assert_eq!(stereo_to_mono(&Samples::new(&[i32::MAX, i32::MAX])), [i32::MAX], "l + r would overflow");
}

#[test]
fn no_bounds_checks_in_the_loops() {
    let data: Vec<i32> = (0..10_000).collect();
    let (a, b) = (Samples::new(&data), Samples::new(&data));
    dot(&a, &b);
    assert_eq!(a.checks() + b.checks(), 0, "dot still uses an index: that many checks for 10000 samples");

    let a = Samples::new(&data);
    max_jump(&a);
    assert_eq!(a.checks(), 0, "max_jump still uses an index");

    let a = Samples::new(&data);
    stereo_to_mono(&a);
    assert_eq!(a.checks(), 0, "stereo_to_mono still uses an index");
}
