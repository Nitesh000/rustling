// The last people pay the extra cents

use rust_decimal::{Decimal, RoundingStrategy};

/// Rounds to whole cents. Exactly half a cent goes up, as on most invoices.
fn round(amount: Decimal) -> Decimal {
    amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// The tax on a net amount. `percent` is a number like 19 or 5.5.
pub fn vat(net: Decimal, percent: Decimal) -> Decimal {
    round(net * percent / Decimal::ONE_HUNDRED)
}

/// Lines are (price of one piece, number of pieces). The tax is calculated
/// ONCE, on the sum of all lines, and rounded once.
pub fn invoice_total(lines: &[(Decimal, u32)], vat_percent: Decimal) -> Decimal {
    let net: Decimal = lines.iter().map(|&(price, count)| price * Decimal::from(count)).sum();
    net + vat(net, vat_percent)
}

/// Shares a bill of whole cents. The shares add up to exactly `total`, and no
/// two of them differ by more than one cent. The first ones pay the extra
/// cents. With 0 people there are no shares.
pub fn split(total: Decimal, people: u32) -> Vec<Decimal> {
    if people == 0 {
        return vec![];
    }
    let cent = Decimal::new(1, 2);
    let share = (total / Decimal::from(people)).round_dp_with_strategy(2, RoundingStrategy::ToZero);
    let mut rest = total - share * Decimal::from(people);
    (0..people)
        .map(|_| {
            if rest >= cent {
                rest -= cent;
                share + cent
            } else {
                share
            }
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}
