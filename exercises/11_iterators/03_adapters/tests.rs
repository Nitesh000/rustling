use adapters::{Order, error_lines, first_paid, seat_plan, without_header};

fn orders(list: &[(u32, bool)]) -> Vec<Order> {
    list.iter().map(|&(id, paid)| Order { id, paid }).collect()
}

#[test]
fn first_paid_counts_only_paid_orders() {
    let orders = orders(&[(1, false), (2, true), (3, false), (4, true), (5, true)]);
    assert_eq!(first_paid(&orders, 2), [2, 4], "we want two paid orders, wherever they are");
    assert_eq!(first_paid(&orders, 10), [2, 4, 5]);
    assert_eq!(first_paid(&orders, 0), []);
}

#[test]
fn error_lines_have_the_number_from_the_log() {
    let log = "start\nERROR disk full\nretry\nERROR disk still full";
    assert_eq!(
        error_lines(log),
        [(2, "ERROR disk full"), (4, "ERROR disk still full")],
        "people will open the log and jump to this line"
    );
    assert_eq!(error_lines("all is well"), []);
}

#[test]
fn only_the_comment_at_the_top_is_removed() {
    let text = "# Copyright\n# Version 2\nShopping:\n#1 milk\n#2 bread";
    assert_eq!(without_header(text), ["Shopping:", "#1 milk", "#2 bread"]);
    assert_eq!(without_header("no header"), ["no header"]);
    assert!(without_header("# only\n# comments").is_empty());
}

#[test]
fn nobody_disappears_from_the_seat_plan() {
    assert_eq!(
        seat_plan(&["Ada", "Bob", "Eve"], &[11, 12]),
        [("Ada", Some(11)), ("Bob", Some(12)), ("Eve", None)],
        "Eve has no seat, but Eve is still a guest"
    );
    assert_eq!(seat_plan(&["Ada"], &[11, 12, 13]), [("Ada", Some(11))]);
    assert_eq!(seat_plan(&["Ada"], &[]), [("Ada", None)]);
}
