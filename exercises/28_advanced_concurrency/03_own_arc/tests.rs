mod loom_check;

use own_arc::Shared;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn the_last_owner_frees_the_value() {
    struct Noisy<'a>(&'a Cell<u32>);
    impl Drop for Noisy<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let drops = Cell::new(0);
    let a = Shared::new(Noisy(&drops));
    let b = a.clone();
    drop(a);
    assert_eq!(drops.get(), 0, "there is still an owner");
    drop(b);
    assert_eq!(drops.get(), 1);
}

#[test]
fn get_mut_only_for_a_single_owner() {
    let mut a = Shared::new(5);
    *a.get_mut().expect("there is one owner") += 1;
    let b = a.clone();
    assert!(a.get_mut().is_none(), "b would see the change");
    assert_eq!(*b, 6);
    drop(b);
    assert!(a.get_mut().is_some());
}

// From here on: the same source file, checked by loom.
mod sync {
    pub use loom::sync::atomic::{AtomicUsize, fence};
}

#[path = "own_arc.rs"]
#[allow(dead_code)]
mod with_loom;

/// A value that lets loom watch every access, and that counts its drops.
struct Watched {
    value: loom::cell::UnsafeCell<u32>,
    drops: Arc<AtomicUsize>,
}

// SAFETY: not really. If `Shared` has a bug, loom sees it and stops the test.
unsafe impl Sync for Watched {}

impl Watched {
    fn read(&self) -> u32 {
        self.value.with(|value| unsafe { *value })
    }

    fn write(&mut self, new: u32) {
        self.value.with_mut(|value| unsafe { *value = new });
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        self.write(0); // the memory is no longer ours after this
        self.drops.fetch_add(1, Ordering::Relaxed);
    }
}

fn watched() -> (with_loom::Shared<Watched>, Arc<AtomicUsize>) {
    let drops = Arc::new(AtomicUsize::new(0));
    (with_loom::Shared::new(Watched { value: loom::cell::UnsafeCell::new(7), drops: drops.clone() }), drops)
}

#[test]
fn two_threads_leave_at_the_same_time() {
    loom_check::check(|| {
        let (a, drops) = watched();
        let b = a.clone();
        let other = loom::thread::spawn(move || assert_eq!(b.read(), 7));
        assert_eq!(a.read(), 7);
        drop(a);
        other.join().unwrap();
        assert_eq!(drops.load(Ordering::Relaxed), 1, "loom found an order in which the value isn't freed exactly once");
    });
}

#[test]
fn nobody_reads_while_get_mut_writes() {
    loom_check::check(|| {
        let (mut a, _drops) = watched();
        let b = a.clone();
        let other = loom::thread::spawn(move || assert_eq!(b.read(), 7));
        if let Some(value) = a.get_mut() {
            value.write(8);
        }
        other.join().unwrap();
    });
}
