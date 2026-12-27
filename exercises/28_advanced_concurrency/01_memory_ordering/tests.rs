mod loom_check;

use loom::sync::Arc;
use loom::thread;
use memory_ordering::Ticker;

#[test]
fn one_thread_reads_what_it_published() {
    loom_check::check(|| {
        let ticker = Ticker::new();
        assert_eq!(ticker.read(), None, "nothing is published yet");
        ticker.publish(19, 99);
        assert_eq!(ticker.read(), Some((19, 99)));
    });
}

#[test]
fn another_thread_never_sees_half_a_price() {
    loom_check::check(|| {
        let ticker = Arc::new(Ticker::new());
        let writer = {
            let ticker = ticker.clone();
            thread::spawn(move || ticker.publish(19, 99))
        };
        if let Some(price) = ticker.read() {
            assert_eq!(price, (19, 99), "loom found an order of events in which `ready` is true, but the price isn't there yet");
        }
        writer.join().unwrap();
        assert_eq!(ticker.read(), Some((19, 99)), "after join everything is visible");
    });
}
