use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::MutexGuard;
use std::thread;

use send_sync::Owned;

/// `true` if the type implements the trait. An inherent constant wins over one
/// from a trait, and it only exists when the bound holds.
macro_rules! implements {
    ($ty:ty: $bound:ident) => {{
        #[allow(dead_code)]
        struct Probe<T>(PhantomData<T>);
        #[allow(dead_code)]
        trait Otherwise {
            const YES: bool = false;
        }
        impl<T> Otherwise for Probe<T> {}
        #[allow(dead_code)]
        impl<T: $bound> Probe<T> {
            const YES: bool = true;
        }
        <Probe<$ty>>::YES
    }};
}

#[test]
fn moves_to_another_thread_and_back() {
    let mut names = Owned::new(vec!["Ada".to_string()]);
    let names = thread::spawn(move || {
        names.push("Grace".to_string());
        names
    })
    .join()
    .unwrap();
    assert_eq!(*names, ["Ada", "Grace"]);
}

#[test]
fn many_threads_read_one_value() {
    let table = Owned::new([10, 20, 30]);
    let sum: i32 = thread::scope(|s| {
        let table = &table;
        let readers: Vec<_> = (0..3).map(|i| s.spawn(move || table[i])).collect();
        readers.into_iter().map(|r| r.join().unwrap()).sum()
    });
    assert_eq!(sum, 60);
}

#[test]
fn an_rc_must_stay_in_its_thread() {
    assert!(
        !implements!(Owned<Rc<i32>>: Send),
        "Owned<Rc<i32>> is Send now. Two threads could change the counter of the Rc at the same time"
    );
    assert!(!implements!(Owned<Rc<i32>>: Sync), "Owned<Rc<i32>> is Sync now: another thread could clone the Rc");
}

#[test]
fn a_cell_may_move_but_not_be_shared() {
    assert!(implements!(Owned<Cell<i32>>: Send), "a Cell may move to another thread, so an Owned<Cell> may too");
    assert!(
        !implements!(Owned<Cell<i32>>: Sync),
        "Owned<Cell<i32>> is Sync now. Two threads could call set() at the same time. `T: Send` isn't enough here"
    );
}

#[test]
fn a_mutex_guard_may_be_shared_but_not_move() {
    assert!(
        implements!(Owned<MutexGuard<'static, i32>>: Sync),
        "sharing an Owned<T> only gives others a &T, so `T: Sync` is enough"
    );
    assert!(
        !implements!(Owned<MutexGuard<'static, i32>>: Send),
        "Owned<MutexGuard> is Send now, but a mutex must be unlocked by the thread that locked it"
    );
}
