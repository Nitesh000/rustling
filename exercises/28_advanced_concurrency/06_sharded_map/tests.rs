use sharded_map::ShardedMap;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn works_like_a_map() {
    for shards in [1, 3, 16] {
        let map = ShardedMap::new(shards);
        assert!(map.is_empty());
        for n in 0..100 {
            map.update(format!("user {n}"), |visits: &mut u32| *visits += n);
        }
        assert_eq!(map.len(), 100, "count the keys of all {shards} shards");
        for n in 0..100 {
            assert_eq!(map.get(&format!("user {n}")), Some(n), "every call must look in the same shard for the same key");
        }
        assert_eq!(map.remove(&"user 5".to_string()), Some(5));
        assert_eq!(map.get(&"user 5".to_string()), None);
        assert_eq!(map.len(), 99);
    }
}

#[test]
fn update_returns_the_result_of_the_edit() {
    let map = ShardedMap::new(4);
    map.update("cart", |items: &mut Vec<&str>| items.push("tea"));
    assert_eq!(map.update("cart", |items| items.len()), 1);
}

#[test]
fn no_update_gets_lost() {
    let map = ShardedMap::new(8);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| (0..2000).for_each(|n| map.update(n % 10, |count: &mut u32| *count += 1)));
        }
    });
    assert!((0..10).all(|key| map.get(&key) == Some(1600)));
}

#[test]
fn a_slow_update_does_not_stop_the_other_keys() {
    let map = ShardedMap::new(16);
    let (done, finished) = mpsc::channel();
    let was_free = std::thread::scope(|scope| {
        map.update(0, |value: &mut u32| {
            *value = 1;
            // Key 0 is locked now. Of 50 other keys, most live in other shards.
            for key in 1..=50 {
                let (map, done) = (&map, done.clone());
                scope.spawn(move || {
                    map.update(key, |value| *value = 1);
                    // The receiver is gone after a failure. That is fine.
                    let _ = done.send(key);
                });
            }
            // A generous limit that only a wrong solution reaches.
            finished.recv_timeout(Duration::from_secs(5)).is_ok()
        })
    });
    assert!(was_free, "while one key is being updated, all other keys have to wait too");
    assert_eq!(map.len(), 51);
}
