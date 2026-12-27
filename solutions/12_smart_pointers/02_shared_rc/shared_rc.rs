// shared_rc: One value, several owners (one possible solution)

use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug)]
pub struct Catalog {
    pub prices: HashMap<String, u32>,
}

pub struct Shop {
    pub name: String,
    catalog: Rc<Catalog>,
}

/// Opens one shop for every name. All of them use the same catalog.
pub fn open_shops(catalog: Catalog, names: &[&str]) -> Vec<Shop> {
    let catalog = Rc::new(catalog);
    let mut shops = Vec::new();
    for name in names {
        // `Rc::clone(&x)` is the same as `x.clone()`. The long form shows the
        // reader that this is cheap.
        shops.push(Shop { name: name.to_string(), catalog: Rc::clone(&catalog) });
    }
    shops
    // Our own `catalog` ends here, so only the shops are counted.
}

impl Shop {
    pub fn catalog(&self) -> &Catalog {
        // `&Rc<Catalog>` turns into `&Catalog` without help.
        &self.catalog
    }

    /// Opens another shop that uses the same catalog.
    pub fn open_branch(&self, name: &str) -> Shop {
        Shop { name: name.to_string(), catalog: Rc::clone(&self.catalog) }
    }

    /// How many shops use this catalog at the moment, with this one.
    pub fn shops_with_this_catalog(&self) -> usize {
        Rc::strong_count(&self.catalog)
    }

    /// Closes the shop. The last shop gives the catalog back. For all others the
    /// result is `None`, because somebody still needs it.
    pub fn close(self) -> Option<Catalog> {
        // Only the last owner may take the value out of the Rc.
        Rc::into_inner(self.catalog)
    }
}
