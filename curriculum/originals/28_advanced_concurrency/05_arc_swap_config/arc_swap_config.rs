// arc_swap_config: New settings without a restart
//
// Every request reads the settings, but they change perhaps once a day. An
// `RwLock` works, but all readers fight for its counter. `ArcSwap` holds an
// `Arc` that can be replaced as a whole, and reading it never waits:
//
//     let settings = ArcSwap::from_pointee(Settings::default());
//     let now = settings.load();                 // the current version
//     settings.store(Arc::new(new_settings));    // later loads see the new one
//
// Whoever loaded the old version keeps it until they are finished.
//
// YOUR TASK: customers report invoices in dollars with the tax rate of
// Germany. And of two changes made at the same time, one sometimes gets lost.
// Repair both.
//
// Check it:  cargo run -- check arc_swap_config
// Stuck?     cargo run -- hint arc_swap_config

use arc_swap::ArcSwap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub currency: String,
    pub tax_percent: u64,
    pub maintenance: bool,
}

#[derive(Debug, PartialEq)]
pub struct Invoice {
    pub currency: String,
    pub total_cents: u64,
}

pub struct Shop {
    settings: ArcSwap<Settings>,
}

impl Shop {
    pub fn new(settings: Settings) -> Self {
        Shop { settings: ArcSwap::from_pointee(settings) }
    }

    pub fn settings(&self) -> Arc<Settings> {
        self.settings.load_full()
    }

    /// Replaces all settings.
    pub fn replace(&self, settings: Settings) {
        self.settings.store(Arc::new(settings));
    }

    /// Changes a part of the settings. `edit` may run more than once.
    pub fn change(&self, edit: impl Fn(&mut Settings)) {
        let mut settings = Settings::clone(&self.settings.load());
        edit(&mut settings);
        self.settings.store(Arc::new(settings));
    }

    /// `load_prices` asks the database for the net prices in the given
    /// currency, which takes a while.
    pub fn invoice(&self, load_prices: impl FnOnce(&str) -> Vec<u64>) -> Invoice {
        let currency = self.settings.load().currency.clone();
        let net: u64 = load_prices(&currency).iter().sum();
        let tax = net * self.settings.load().tax_percent / 100;
        Invoice { currency, total_cents: net + tax }
    }
}
