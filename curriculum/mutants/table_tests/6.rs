// Express is free for heavy parcels to Europe

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Home,
    Europe,
    World,
}

/// Shipping costs in cents.
///
/// | Weight          | Home | Europe | World |
/// |-----------------|------|--------|-------|
/// | up to 500 g     |  390 |    690 |  1290 |
/// | up to 2000 g    |  590 |   1190 |  2490 |
/// | up to 10000 g   |  990 |   1990 |   --- |
///
/// Express costs 800 more, and isn't offered for `World`. `None` means that we
/// don't ship this parcel. That includes a weight of 0.
pub fn shipping(grams: u32, zone: Zone, express: bool) -> Option<u32> {
    let base = match (grams, zone) {
        (0, _) => return None,
        (..=500, Zone::Home) => 390,
        (..=500, Zone::Europe) => 690,
        (..=500, Zone::World) => 1290,
        (..=2000, Zone::Home) => 590,
        (..=2000, Zone::Europe) => 1190,
        (..=2000, Zone::World) => 2490,
        (..=10_000, Zone::Home) => 990,
        (..=10_000, Zone::Europe) => 1990,
        _ => return None,
    };
    match (express, zone) {
        (false, _) => Some(base),
        (true, Zone::Europe) if grams > 2000 => Some(base),
        (true, Zone::World) => None,
        (true, _) => Some(base + 800),
    }
}
