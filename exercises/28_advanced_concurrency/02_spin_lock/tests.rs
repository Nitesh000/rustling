mod loom_check;

use spin_lock::SpinLock;

#[test]
fn only_one_owner_at_a_time() {
    let lock = SpinLock::new(1);
    let mut guard = lock.try_lock().expect("a new lock is free");
    *guard += 1;
    assert!(lock.try_lock().is_none(), "the lock is taken");
    assert!(lock.try_lock().is_none(), "a failed try_lock must not unlock it");
    drop(guard);
    assert_eq!(lock.try_lock().map(|value| *value), Some(2), "dropping the guard unlocks");
    assert_eq!(*lock.lock(), 2);
}

#[test]
fn a_panic_unlocks_too() {
    let lock = SpinLock::new(1);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = lock.try_lock();
        panic!("this panic is part of the test");
    }));
    assert!(result.is_err());
    assert!(lock.try_lock().is_some(), "the owner is gone, so the lock must be free");
}

#[test]
fn many_threads_count_together() {
    // First make sure that `lock` can't wait forever because nobody unlocks.
    only_one_owner_at_a_time();
    let lock = SpinLock::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| (0..1000).for_each(|_| *lock.lock() += 1));
        }
    });
    assert_eq!(*lock.lock(), 4000);
}

// From here on: the same source file, checked by loom.
mod sync {
    pub use loom::cell::UnsafeCell;
    pub use loom::hint::spin_loop;
    use loom::sync::atomic::AtomicBool as Loom;
    use std::sync::atomic::Ordering;

    /// Loom's `AtomicBool`, except for one thing: a `swap` that wouldn't change
    /// the value doesn't write. That makes no difference for the lock, but with
    /// a write in every round of a waiting loop, loom would never finish.
    pub struct AtomicBool(Loom);

    #[allow(dead_code)]
    impl AtomicBool {
        pub fn new(value: bool) -> Self {
            AtomicBool(Loom::new(value))
        }

        pub fn load(&self, order: Ordering) -> bool {
            self.0.load(order)
        }

        pub fn store(&self, value: bool, order: Ordering) {
            self.0.store(value, order);
        }

        pub fn swap(&self, new: bool, order: Ordering) -> bool {
            self.compare_exchange(!new, new, order, Ordering::Relaxed).unwrap_or_else(|old| old)
        }

        pub fn compare_exchange(&self, old: bool, new: bool, ok: Ordering, err: Ordering) -> Result<bool, bool> {
            self.0.compare_exchange(old, new, ok, err)
        }

        pub fn compare_exchange_weak(&self, old: bool, new: bool, ok: Ordering, err: Ordering) -> Result<bool, bool> {
            self.0.compare_exchange_weak(old, new, ok, err)
        }
    }
}

#[path = "spin_lock.rs"]
#[allow(dead_code)]
mod with_loom;

#[test]
fn the_next_owner_sees_all_writes() {
    loom_check::check(|| {
        let lock = loom::sync::Arc::new(with_loom::SpinLock::new(0));
        let other = {
            let lock = lock.clone();
            loom::thread::spawn(move || {
                if let Some(mut value) = lock.try_lock() {
                    *value += 1;
                    return 1;
                }
                0
            })
        };
        *lock.lock() += 1;
        let added = other.join().unwrap();
        assert_eq!(*lock.lock(), 1 + added, "an addition got lost");
    });
}
