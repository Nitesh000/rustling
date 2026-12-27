use domain_types::{InvalidOrder, Order, OrderRow, Status};
use serde_json::{Value, json};

fn order(status: &str, payment: Value, tracking: Value, lines: Value) -> Result<Order, InvalidOrder> {
    let row = json!({"id": 7, "status": status, "payment": payment, "tracking": tracking, "lines": lines});
    serde_json::from_value::<OrderRow>(row).unwrap().try_into()
}

fn tea() -> Value {
    json!([{"product": "tea", "count": 2, "cents": 350}])
}

const NULL: Value = Value::Null;

#[test]
fn valid_orders() {
    let open = order("open", NULL, NULL, tea()).unwrap();
    assert_eq!((open.id, &open.status), (7, &Status::Open));
    assert_eq!((open.lines.first.product.as_str(), open.lines.first.count.get(), open.lines.first.cents), ("tea", 2, 350));
    assert!(open.lines.rest.is_empty());
    assert_eq!(order("paid", json!(5), NULL, tea()).unwrap().status, Status::Paid { payment: 5 });
    assert_eq!(order("shipped", json!(5), json!("T1"), tea()).unwrap().status, Status::Shipped { payment: 5, tracking: "T1".into() });
}

#[test]
fn the_status_decides_which_fields_exist() {
    use InvalidOrder::*;
    let check = |status: &str, payment, tracking| order(status, payment, tracking, tea()).unwrap_err();
    assert_eq!(check("open", json!(5), NULL), Unexpected("payment"));
    assert_eq!(check("open", NULL, json!("T1")), Unexpected("tracking"));
    assert_eq!(check("paid", NULL, NULL), Missing("payment"));
    assert_eq!(check("paid", json!(5), json!("T1")), Unexpected("tracking"));
    assert_eq!(check("shipped", json!(5), NULL), Missing("tracking"));
    assert_eq!(check("shipped", NULL, NULL), Missing("payment"), "payment is checked first");
    assert_eq!(check("Paid?", json!(5), NULL), UnknownStatus("Paid?".into()));
}

#[test]
fn bad_lines() {
    let check = |lines| order("open", NULL, NULL, lines).unwrap_err();
    assert_eq!(check(json!([])), InvalidOrder::NoLines);
    assert_eq!(check(json!([{"product": "tea", "count": 0, "cents": 1}])), InvalidOrder::BadLine(0));
    let good = json!({"product": "tea", "count": 1, "cents": 1});
    assert_eq!(check(json!([good, {"product": "cup", "count": -1, "cents": 1}])), InvalidOrder::BadLine(1));
    assert_eq!(check(json!([good, good, {"product": "cup", "count": 1, "cents": -1}])), InvalidOrder::BadLine(2));
    assert_eq!(check(json!([{"product": "tea", "count": 4_294_967_297_i64, "cents": 1}])), InvalidOrder::BadLine(0), "`as u32` turns this count into 1");
    assert_eq!(order("lost", NULL, NULL, json!([])).unwrap_err(), InvalidOrder::UnknownStatus("lost".into()), "the status is checked first");
}

#[test]
fn total_and_most_expensive() {
    let lines = json!([
        {"product": "tea", "count": 2, "cents": 350},
        {"product": "pan", "count": 1, "cents": 2000},
        {"product": "pot", "count": 1, "cents": 2000},
        {"product": "gift", "count": 1, "cents": 0},
    ]);
    let order = order("open", NULL, NULL, lines).unwrap();
    assert_eq!(order.total(), 4700);
    assert_eq!(order.most_expensive().product, "pan", "the first of two equal prices");
}

#[test]
fn large_totals() {
    let order = order("open", NULL, NULL, json!([{"product": "x", "count": u32::MAX, "cents": u32::MAX}])).unwrap();
    assert_eq!(order.total(), u64::from(u32::MAX) * u64::from(u32::MAX), "multiply in u64");
}

#[test]
fn refunds() {
    assert_eq!(order("open", NULL, NULL, tea()).unwrap().refund(), None);
    assert_eq!(order("paid", json!(5), NULL, tea()).unwrap().refund(), Some(5));
    assert_eq!(order("shipped", json!(5), json!("T1"), tea()).unwrap().refund(), None);
}
