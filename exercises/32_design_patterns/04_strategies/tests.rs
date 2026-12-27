use strategies::{Discount, Item, Offer, PercentOff, PriceList, one_free_of};

fn item(name: &str, cents: u64, count: u64) -> Item {
    Item { name: name.to_string(), cents, count }
}

fn offer(rule: &str, cents: u64) -> Offer {
    Offer { rule: Some(rule.to_string()), cents }
}

#[test]
fn percent_off_from_a_minimum() {
    let rule = PercentOff { percent: 10, from_total: 1000 };
    assert_eq!(rule.saving(&[item("pan", 999, 1)]), 0, "9.99 is below the minimum");
    assert_eq!(rule.saving(&[item("pan", 500, 2)]), 100, "the minimum itself is enough");
    assert_eq!(rule.saving(&[item("pan", 1009, 1)]), 100, "fractions are dropped");
}

#[test]
fn one_piece_is_free() {
    let rule = one_free_of(3);
    assert_eq!(rule.saving(&[item("cup", 400, 2)]), 0);
    assert_eq!(rule.saving(&[item("cup", 400, 3)]), 400);
    assert_eq!(rule.saving(&[item("cup", 400, 7)]), 800);
    assert_eq!(rule.saving(&[item("cup", 400, 2), item("pan", 2000, 1)]), 0, "three pieces, but not of the same item");
}

#[test]
fn without_a_saving_there_is_no_rule() {
    let cart = [item("cup", 400, 2)];
    let full = Offer { rule: None, cents: 800 };
    assert_eq!(PriceList::default().offer(&cart), full);
    assert_eq!(PriceList::default().with("3 for 2", one_free_of(3)).offer(&cart), full, "a rule that saves nothing isn't used");
}

#[test]
fn the_best_rule_wins() {
    let prices = PriceList::default()
        .with("3 for 2", one_free_of(3))
        .with("10 percent", PercentOff { percent: 10, from_total: 0 });
    assert_eq!(prices.offer(&[item("cup", 400, 3)]), offer("3 for 2", 800));
    assert_eq!(prices.offer(&[item("cup", 400, 2)]), offer("10 percent", 720));
}

#[test]
fn the_first_of_two_equal_rules_wins() {
    let prices = PriceList::default().with("first", |_: &[Item]| 50).with("second", |_: &[Item]| 50);
    assert_eq!(prices.offer(&[item("cup", 400, 1)]), offer("first", 350));
}

#[test]
fn closures_are_rules_too() {
    let free_pans = |cart: &[Item]| cart.iter().filter(|i| i.name == "pan").map(|i| i.cents * i.count).sum::<u64>();
    let prices = PriceList::default().with("free pans", free_pans).with("bug", |_: &[Item]| 0);
    assert_eq!(prices.offer(&[item("pan", 2000, 1), item("cup", 400, 1)]), offer("free pans", 400));

    let too_much = PriceList::default().with("voucher", |_: &[Item]| 1000);
    assert_eq!(too_much.offer(&[item("cup", 400, 1)]), offer("voucher", 0), "the shop never pays the customer");
}
