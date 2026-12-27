use equality_order::{Email, Priority, Ticket};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};

fn ticket(title: &str, priority: Priority, waiting_days: u32) -> Ticket {
    Ticket { title: title.to_string(), priority, waiting_days }
}

#[test]
fn equal_addresses_are_one_entry_in_a_set() {
    let upper = Email("Ada@Example.com".to_string());
    let lower = Email("ada@example.com".to_string());
    assert_eq!(upper, lower);
    assert_ne!(upper, Email("bob@example.com".to_string()));

    let mut receivers = HashSet::new();
    receivers.insert(upper);
    receivers.insert(lower);
    assert_eq!(receivers.len(), 1, "a HashSet looks at the hash first. Equal values with different hashes are never compared");
    assert!(receivers.contains(&Email("ADA@EXAMPLE.COM".to_string())));
}

#[test]
fn the_text_of_an_address_is_kept() {
    assert_eq!(Email("Ada@Example.com".to_string()).0, "Ada@Example.com", "comparing must not change how it is shown");
}

#[test]
fn urgent_is_the_greatest_priority() {
    assert!(Priority::Urgent > Priority::Normal, "Urgent must be greater than Normal");
    assert!(Priority::Normal > Priority::Low, "Normal must be greater than Low");
}

#[test]
fn priority_then_waiting_time_then_title() {
    use Priority::*;
    assert!(ticket("a", Urgent, 0) > ticket("z", Normal, 90), "the priority decides before anything else");
    assert!(ticket("a", Normal, 5) > ticket("z", Normal, 4), "with the same priority, the longer wait is greater");
    assert!(ticket("b", Low, 1) > ticket("a", Low, 1), "then the title decides");
    assert_eq!(ticket("a", Low, 1).cmp(&ticket("a", Low, 1)), Ordering::Equal);
}

#[test]
fn cmp_and_partial_cmp_agree() {
    use Priority::*;
    let all = [ticket("a", Urgent, 0), ticket("b", Urgent, 0), ticket("a", Normal, 9), ticket("a", Low, 9)];
    for a in &all {
        for b in &all {
            assert_eq!(a.partial_cmp(b), Some(a.cmp(b)), "a = {a:?}, b = {b:?}");
            assert_eq!(a.cmp(b) == Ordering::Equal, a == b, "Equal must mean ==: a = {a:?}, b = {b:?}");
        }
    }
}

#[test]
fn the_desk_works_on_the_right_ticket_first() {
    let mut desk = BinaryHeap::new();
    desk.push(ticket("printer is slow", Priority::Low, 30));
    desk.push(ticket("no internet", Priority::Urgent, 1));
    desk.push(ticket("server is down", Priority::Urgent, 2));
    desk.push(ticket("new mouse", Priority::Normal, 3));
    let mut titles = Vec::new();
    while let Some(ticket) = desk.pop() {
        titles.push(ticket.title);
    }
    assert_eq!(titles, ["server is down", "no internet", "new mouse", "printer is slow"]);
}
