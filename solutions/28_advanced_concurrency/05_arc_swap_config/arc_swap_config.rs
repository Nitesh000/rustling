// arc_swap_config: New settings without a restart (one possible solution)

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
        // "Read, copy, update": if somebody else stored a new version since we
        // loaded ours, `rcu` starts again with that one. A load followed by a
        // store would silently overwrite it.
        self.settings.rcu(|current| {
            let mut settings = Settings::clone(current);
            edit(&mut settings);
            settings
        });
    }

    /// `load_prices` asks the database for the net prices in the given
    /// currency, which takes a while.
    pub fn invoice(&self, load_prices: impl FnOnce(&str) -> Vec<u64>) -> Invoice {
        // One request, one version. Every further `load` could return settings
        // that don't belong to the first ones. `load_full` returns a real `Arc`,
        // which is better than the guard of `load` for something that takes long.
        let settings = self.settings.load_full();
        let net: u64 = load_prices(&settings.currency).iter().sum();
        let tax = net * settings.tax_percent / 100;
        Invoice { currency: settings.currency.clone(), total_cents: net + tax }
    }
}
