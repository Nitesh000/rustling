// repositories: The contract behind the trait
//
// A repository hides where data is stored. The business code sees only the
// trait. In production it is a database, in tests a `BTreeMap`. That only works
// if both behave the same, also in the corners: what if the id is unknown? Is
// the list sorted? What if two people save at the same time?
//
// So teams write the tests against the TRAIT, and run them for every
// implementation:
//
//     fn finds_what_was_saved(repo: &mut dyn ProductRepository) { ... }
//
// YOUR TASK: repositories.rs is correct. We also have repositories with one bug
// each. Write tests that pass for the correct one and fail for every bug. Read
// the comments of the trait: every sentence is a promise that can be broken.
//
// Check it:  cargo run -- check repositories
// Stuck?     cargo run -- hint repositories

use repositories::{MemoryRepository, Product, ProductRepository};

/// A product that was never saved.
fn new(id: u32, name: &str) -> Product {
    Product { id, name: name.to_string(), version: 0 }
}

fn finds_what_was_saved(repo: &mut dyn ProductRepository) {
    repo.save(new(1, "tea")).unwrap();
    assert_eq!(repo.find(1).unwrap().name, "tea");
}

#[test]
fn memory_repository_keeps_the_contract() {
    // A new repository for every part, so that they don't disturb each other.
    finds_what_was_saved(&mut MemoryRepository::default());
    // TODO: more parts
}
