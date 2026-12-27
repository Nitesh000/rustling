use fixed_point::Fixed;

fn fx(value: f64) -> Fixed {
    Fixed::from_bits((value * 65536.0).round() as i32)
}

#[test]
fn adds() {
    assert_eq!(fx(1.5) + fx(2.25), fx(3.75));
    assert_eq!(fx(1.5) + fx(-2.0), fx(-0.5));
}

#[test]
fn multiplies() {
    assert_eq!(fx(1.5) * fx(2.5), fx(3.75));
    assert_eq!(fx(-1.5) * fx(0.5), fx(-0.75));
    assert_eq!(fx(200.0) * fx(100.0), fx(20_000.0), "the product needs 64 bits before you scale it down");
}

#[test]
fn a_product_goes_to_the_nearest_unit() {
    let smallest = Fixed::from_bits(1);
    assert_eq!((smallest * fx(0.75)).to_bits(), 1, "3/4 of a unit is nearer to 1 than to 0");
    assert_eq!((smallest * fx(0.25)).to_bits(), 0, "1/4 of a unit is nearer to 0");
    assert_eq!((Fixed::from_bits(-1) * fx(0.75)).to_bits(), -1);
    assert_eq!((Fixed::from_bits(-1) * fx(0.25)).to_bits(), 0, "-1/4 of a unit is nearer to 0 than to -1");
}

#[test]
fn too_big_stops_at_the_end() {
    assert_eq!(fx(30_000.0) + fx(30_000.0), Fixed::MAX, "an overflow must not change the sign");
    assert_eq!(fx(-30_000.0) + fx(-30_000.0), Fixed::MIN);
    assert_eq!(fx(300.0) * fx(300.0), Fixed::MAX);
    assert_eq!(fx(-300.0) * fx(300.0), Fixed::MIN);
    assert_eq!(Fixed::MIN * Fixed::MIN, Fixed::MAX);
}

#[test]
fn divides() {
    assert_eq!(fx(7.5).checked_div(fx(2.5)), Some(fx(3.0)));
    assert_eq!(fx(-1.0).checked_div(fx(4.0)), Some(fx(-0.25)));
    let third = fx(1.0).checked_div(fx(3.0)).unwrap();
    assert!((21845..=21846).contains(&third.to_bits()), "1/3 is about 0.33333");
    assert_eq!(fx(1.0).checked_div(fx(0.0)), None);
    assert_eq!(fx(20_000.0).checked_div(fx(0.5)), Some(Fixed::MAX), "40000 is too big");
    assert_eq!(Fixed::MIN.checked_div(fx(-1.0)), Some(Fixed::MAX));
}

#[test]
fn rounds() {
    let cases = [(2.4, 2), (2.5, 3), (2.6, 3), (-2.4, -2), (-2.5, -2), (-2.6, -3), (0.0, 0)];
    for (value, want) in cases {
        assert_eq!(fx(value).round(), want, "{value}");
    }
    assert_eq!(Fixed::MAX.round(), 32_768, "adding a half must not overflow");
}

#[test]
fn prints() {
    assert_eq!(fx(2.5).to_string(), "2.500");
    assert_eq!(fx(3.0625).to_string(), "3.063", "the zero behind the point must not get lost, and 0.0625 is rounded");
    assert_eq!(Fixed::from_int(-7).to_string(), "-7.000");
    assert_eq!(fx(-1.25).to_string(), "-1.250");
    assert_eq!(fx(-0.25).to_string(), "-0.250", "the whole part is 0, and 0 has no minus sign");
    assert_eq!(fx(0.9999).to_string(), "1.000", "rounding can change the whole part");
    assert_eq!(Fixed::MIN.to_string(), "-32768.000", "-i32::MIN doesn't fit into an i32");
}
