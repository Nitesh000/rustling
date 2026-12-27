// shared_rc: One value, several owners
//
// Normally a value has one owner. Sometimes several parts of a program need the
// same value, and nobody knows who will be finished last. `Rc` ("reference
// counted") allows that:
//
//     let a = Rc::new(data);
//     let b = Rc::clone(&a);      // copies a pointer and counts: 2 owners
//     Rc::strong_count(&a)        // 2
//
// `Rc::clone` never copies the data. The last owner that goes away takes the
// data with it. An `Rc` only lends the data for reading, and it stays in one
// thread. (For several threads there is `Arc`.)
//
// The catalog below is huge, so there must be only one in memory. Every shop
// needs it, and shops open and close at any time.
//
// YOUR TASK: let the shops share the catalog. Don't make `Catalog` cloneable, and
// leave the signatures of the public functions as they are.
//
// Check it:  cargo run -- check shared_rc
// Stuck?     cargo run -- hint shared_rc

use std::collections::HashMap;

#[derive(Debug)]
pub struct Catalog {
    pub prices: HashMap<String, u32>,
}

pub struct Shop {
    pub name: String,
    catalog: Catalog,
}

/// Opens one shop for every name. All of them use the same catalog.
pub fn open_shops(catalog: Catalog, names: &[&str]) -> Vec<Shop> {
    let mut shops = Vec::new();
    for name in names {
        shops.push(Shop { name: name.to_string(), catalog });
    }
    shops
}

impl Shop {
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// Opens another shop that uses the same catalog.
    pub fn open_branch(&self, name: &str) -> Shop {
        Shop { name: name.to_string(), catalog: self.catalog }
    }

    /// How many shops use this catalog at the moment, with this one.
    pub fn shops_with_this_catalog(&self) -> usize {
        1 // TODO
    }

    /// Closes the shop. The last shop gives the catalog back. For all others the
    /// result is `None`, because somebody still needs it.
    pub fn close(self) -> Option<Catalog> {
        Some(self.catalog)
    }
}
