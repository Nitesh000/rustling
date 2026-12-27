use cqrs::{Event, Problem, RevenueTable};

fn price(product: &str, cents: u64) -> Event {
    Event::PriceChanged { product: product.into(), cents }
}

fn ordered(order: u32, product: &str, count: u64) -> Event {
    Event::Ordered { order, product: product.into(), count }
}

fn cancelled(order: u32) -> Event {
    Event::Cancelled { order }
}

/// Feeds the events, of which the first has the position `first`.
fn feed(table: &mut RevenueTable, first: u64, events: &[Event]) {
    for (position, event) in (first..).zip(events) {
        table.handle(position, event).unwrap_or_else(|problem| panic!("{event:?} at {position}: {problem:?}"));
    }
}

#[test]
fn adds_up_the_revenue() {
    let mut table = RevenueTable::default();
    assert_eq!(table.best_seller(), None);
    feed(&mut table, 1, &[price("tea", 300), price("cup", 500), ordered(1, "tea", 2), ordered(2, "cup", 1), ordered(3, "tea", 1)]);
    assert_eq!((table.revenue("tea"), table.revenue("cup"), table.revenue("pan")), (900, 500, 0));
    assert_eq!(table.best_seller(), Some("tea"));
}

#[test]
fn events_that_come_again_change_nothing() {
    let mut table = RevenueTable::default();
    let events = [price("tea", 300), ordered(1, "tea", 1), price("tea", 400), ordered(2, "tea", 1), cancelled(1)];
    feed(&mut table, 1, &events);
    assert_eq!(table.revenue("tea"), 400);

    feed(&mut table, 5, &events[4..]);
    feed(&mut table, 1, &events);
    assert_eq!(table.revenue("tea"), 400, "the queue has sent the same events again, but nobody has ordered again");
    feed(&mut table, 2, &events[1..3]);
    feed(&mut table, 6, &[ordered(3, "tea", 1)]);
    assert_eq!(table.revenue("tea"), 800, "event 6 is new, and the price is 400");
}

#[test]
fn a_missing_event_is_reported() {
    let mut table = RevenueTable::default();
    feed(&mut table, 1, &[price("tea", 300)]);
    assert_eq!(table.handle(3, &ordered(1, "tea", 1)), Err(Problem::Gap { expected: 2 }));
    assert_eq!(table.revenue("tea"), 0, "an event after a gap must not count");
    feed(&mut table, 2, &[price("tea", 200), ordered(1, "tea", 1)]);
    assert_eq!(table.revenue("tea"), 200, "after the gap is filled, it goes on");
}

#[test]
fn a_cancelled_order_takes_back_what_it_brought() {
    let mut table = RevenueTable::default();
    feed(&mut table, 1, &[price("tea", 300), ordered(1, "tea", 2), ordered(2, "tea", 1), price("tea", 100), cancelled(1)]);
    assert_eq!(table.revenue("tea"), 300, "order 1 brought 600 at the old price, so 600 have to go");
    feed(&mut table, 6, &[cancelled(1), cancelled(99), price("tea", 1000), cancelled(2)]);
    assert_eq!(table.revenue("tea"), 0, "cancelling twice, or an unknown order, changes nothing");
}
