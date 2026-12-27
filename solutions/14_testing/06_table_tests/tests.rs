// table_tests: One test, many cases (one possible solution)

use rstest::rstest;
use table_tests::Zone::{self, *};
use table_tests::shipping;

// Each price appears at both ends of its range: 1 and 500, 501 and 2000, ...
#[rstest]
#[case::small_at_home(1, Home, 390)]
#[case::small_at_home_limit(500, Home, 390)]
#[case::medium_at_home(501, Home, 590)]
#[case::medium_at_home_limit(2000, Home, 590)]
#[case::large_at_home(2001, Home, 990)]
#[case::large_at_home_limit(10_000, Home, 990)]
#[case::small_in_europe(1, Europe, 690)]
#[case::small_in_europe_limit(500, Europe, 690)]
#[case::medium_in_europe(501, Europe, 1190)]
#[case::medium_in_europe_limit(2000, Europe, 1190)]
#[case::large_in_europe(2001, Europe, 1990)]
#[case::large_in_europe_limit(10_000, Europe, 1990)]
#[case::small_far_away(1, World, 1290)]
#[case::small_far_away_limit(500, World, 1290)]
#[case::medium_far_away(501, World, 2490)]
#[case::medium_far_away_limit(2000, World, 2490)]
fn normal_shipping(#[case] grams: u32, #[case] zone: Zone, #[case] expected: u32) {
    assert_eq!(shipping(grams, zone, false), Some(expected));
}

#[rstest]
#[case::nothing_inside(0, Home)]
#[case::nothing_for_the_world(0, World)]
#[case::too_heavy(10_001, Home)]
#[case::too_heavy_for_europe(10_001, Europe)]
#[case::too_heavy_for_the_world(2001, World)]
fn parcels_we_refuse(#[case] grams: u32, #[case] zone: Zone, #[values(false, true)] express: bool) {
    assert_eq!(shipping(grams, zone, express), None);
}

// The rule holds for every combination, so the test compares two calls and
// needs no table.
#[rstest]
fn express_costs_800_more(#[values(1, 1000, 5000)] grams: u32, #[values(Home, Europe)] zone: Zone) {
    let normal = shipping(grams, zone, false).unwrap();
    assert_eq!(shipping(grams, zone, true), Some(normal + 800));
}

#[rstest]
fn no_express_around_the_world(#[values(1, 1000)] grams: u32) {
    assert_eq!(shipping(grams, World, true), None);
}
