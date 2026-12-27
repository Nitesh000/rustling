use arc_swap_config::{Invoice, Settings, Shop};
use std::cell::Cell;

fn settings(currency: &str, tax_percent: u64) -> Settings {
    Settings { currency: currency.to_string(), tax_percent, maintenance: false }
}

fn invoice(currency: &str, total_cents: u64) -> Invoice {
    Invoice { currency: currency.to_string(), total_cents }
}

#[test]
fn new_settings_apply_to_the_next_invoice() {
    let shop = Shop::new(settings("EUR", 19));
    assert_eq!(shop.invoice(|_| vec![100, 900]), invoice("EUR", 1190));
    shop.replace(settings("USD", 7));
    assert_eq!(shop.invoice(|_| vec![1000]), invoice("USD", 1070));
}

#[test]
fn an_invoice_uses_one_version_from_start_to_end() {
    let shop = Shop::new(settings("USD", 7));
    let result = shop.invoice(|currency| {
        assert_eq!(currency, "USD");
        // The settings change while the database is still working.
        shop.replace(settings("EUR", 19));
        vec![1000]
    });
    assert_eq!(result, invoice("USD", 1070), "currency and tax come from two different versions of the settings");
}

#[test]
fn change_keeps_the_other_settings() {
    let shop = Shop::new(settings("EUR", 19));
    shop.change(|s| s.tax_percent = 20);
    assert_eq!(*shop.settings(), settings("EUR", 20));
}

#[test]
fn two_changes_at_the_same_time() {
    let shop = Shop::new(settings("EUR", 19));
    let first_try = Cell::new(true);
    shop.change(|s| {
        // While this change is being prepared, somebody else is faster.
        if first_try.replace(false) {
            shop.change(|s| s.tax_percent = 20);
        }
        s.maintenance = true;
    });
    let now = shop.settings();
    assert!(now.maintenance);
    assert_eq!(now.tax_percent, 20, "the other change was overwritten with an old copy");
}
