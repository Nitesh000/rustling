// A conflict is reported, but the product was overwritten all the same

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: u32,
    pub name: String,
    /// 0 for a product that was never saved. Every save adds 1.
    pub version: u32,
}

#[derive(Debug, PartialEq)]
pub struct Conflict;

/// Looks like a collection of products. Where they really are is hidden.
pub trait ProductRepository {
    fn find(&self, id: u32) -> Option<Product>;

    /// Stores a new product, or a new state of an old one, and returns what was
    /// stored. The version must be the stored one (0 if there is none).
    /// Otherwise somebody else was faster: `Conflict`, and nothing changes.
    fn save(&mut self, product: Product) -> Result<Product, Conflict>;

    /// Returns whether there was something to remove.
    fn remove(&mut self, id: u32) -> bool;

    /// At most `limit` products with an id greater than `after`, ordered by id.
    fn page(&self, after: u32, limit: usize) -> Vec<Product>;
}

#[derive(Default)]
pub struct MemoryRepository {
    products: BTreeMap<u32, Product>,
}

impl ProductRepository for MemoryRepository {
    fn find(&self, id: u32) -> Option<Product> {
        self.products.get(&id).cloned()
    }

    fn save(&mut self, mut product: Product) -> Result<Product, Conflict> {
        let stored = self.products.get(&product.id).map_or(0, |old| old.version);
        if product.version != stored {
            self.products.insert(product.id, product);
            return Err(Conflict);
        }
        product.version += 1;
        self.products.insert(product.id, product.clone());
        Ok(product)
    }

    fn remove(&mut self, id: u32) -> bool {
        self.products.remove(&id).is_some()
    }

    fn page(&self, after: u32, limit: usize) -> Vec<Product> {
        self.products.values().filter(|p| p.id > after).take(limit).cloned().collect()
    }
}
