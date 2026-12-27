use bloom_filters::BloomFilter;

fn filled(n: usize, p: f64) -> BloomFilter {
    let mut f = BloomFilter::new(n, p);
    for i in 0..n {
        f.insert(format!("user:{i}").as_bytes());
    }
    f
}

/// The rate of wrong "maybe" answers for 100,000 keys that aren't there.
fn wrong_rate(f: &BloomFilter) -> f64 {
    let wrong = (0..100_000).filter(|i| f.may_contain(format!("other:{i}").as_bytes())).count();
    wrong as f64 / 100_000.0
}

#[test]
fn the_sizes_follow_the_formulas() {
    let f = BloomFilter::new(1000, 0.01);
    assert_eq!((f.bits(), f.k()), (9600, 7), "9585.06 bits rounded up to a multiple of 64, and k = 6.64");
    let f = BloomFilter::new(1_000_000, 0.001);
    assert_eq!((f.bits(), f.k()), (14_377_600, 10));
}

#[test]
fn an_empty_filter_contains_nothing() {
    let f = BloomFilter::new(100, 0.01);
    assert!(!f.may_contain(b"a") && !f.may_contain(b""));
}

#[test]
fn no_false_negatives() {
    for (n, p) in [(1, 0.5), (10, 0.1), (5000, 0.01), (5000, 0.000_1)] {
        let f = filled(n, p);
        for i in 0..n {
            assert!(f.may_contain(format!("user:{i}").as_bytes()), "n = {n}, p = {p}: user:{i} was inserted");
        }
    }
}

#[test]
fn few_false_positives() {
    for p in [0.1, 0.01, 0.001] {
        let rate = wrong_rate(&filled(10_000, p));
        assert!(rate < p * 1.5, "the rate should be about {p}, but it is {rate}");
        assert!(rate > p * 0.3, "a rate of {rate} instead of {p} is suspiciously good. Are the sizes right?");
    }
}

#[test]
fn strange_sizes_are_harmless() {
    let mut f = BloomFilter::new(0, 0.01);
    f.insert(b"a");
    assert!(f.may_contain(b"a"));
    let f = BloomFilter::new(10, 0.99);
    assert!(f.bits() >= 64 && f.k() >= 1, "with k = 0 every key would be a \"maybe\"");
}

#[test]
fn a_filter_can_be_stored() {
    let f = filled(100, 0.01);
    let bytes = f.to_bytes();
    assert_eq!(bytes.len(), 4 + f.bits() / 8);
    assert_eq!(bytes[..4], [7, 0, 0, 0], "k comes first");
    let back = BloomFilter::from_bytes(&bytes).expect("the bytes are good");
    assert_eq!(back, f);
    assert!(back.may_contain(b"user:42"));
}

#[test]
fn broken_bytes_are_refused() {
    let good = filled(10, 0.01).to_bytes();
    let mut without_k = good.clone();
    without_k[0] = 0;
    for bad in [&[][..], &good[..3], &good[..4], &good[..good.len() - 1], &without_k] {
        assert_eq!(BloomFilter::from_bytes(bad), None, "{bad:?}");
    }
}
