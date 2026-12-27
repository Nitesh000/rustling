use enums::{Payment, fee, receipt_line, still_open};

fn card() -> Payment {
    Payment::Card { last_digits: "1234".to_string() }
}

fn voucher(worth: u64) -> Payment {
    Payment::Voucher { code: "SPRING".to_string(), worth }
}

#[test]
fn receipt_lines() {
    assert_eq!(receipt_line(&Payment::Cash), "cash");
    assert_eq!(receipt_line(&card()), "card ending in 1234");
    assert_eq!(receipt_line(&Payment::Transfer("DE99".to_string())), "transfer from DE99");
    assert_eq!(receipt_line(&voucher(500)), "voucher SPRING");
}

#[test]
fn only_cards_cost_a_fee() {
    assert_eq!(fee(&card(), 2_050), 20);
    assert_eq!(fee(&Payment::Cash, 2_050), 0);
    assert_eq!(fee(&voucher(500), 2_050), 0, "vouchers have no fee");
}

#[test]
fn normal_payments_cover_everything() {
    for payment in [Payment::Cash, card(), Payment::Transfer("DE99".to_string())] {
        assert_eq!(still_open(&payment, 2_000), 0, "after paying with {payment:?}");
    }
}

#[test]
fn a_small_voucher_leaves_a_rest() {
    assert_eq!(
        still_open(&voucher(500), 2_000),
        1_500,
        "a voucher worth 500 pays 500 of 2000. Otherwise the shop gives goods away"
    );
}

#[test]
fn a_big_voucher_covers_everything() {
    assert_eq!(still_open(&voucher(2_000), 2_000), 0);
    assert_eq!(still_open(&voucher(9_000), 2_000), 0, "a voucher worth more than the price leaves nothing to pay");
}
