// repositories: The contract behind the trait (one possible solution)

use repositories::{Conflict, MemoryRepository, Product, ProductRepository};

/// A product that was never saved.
fn new(id: u32, name: &str) -> Product {
    Product { id, name: name.to_string(), version: 0 }
}

/// Every implementation has to pass this. For a database there would be a second
/// test with `check_contract(|| SqlRepository::new(...))`.
fn check_contract<R: ProductRepository>(empty: impl Fn() -> R) {
    finds_what_was_saved(&mut empty());
    every_save_adds_one_to_the_version(&mut empty());
    an_old_version_is_a_conflict(&mut empty());
    remove_says_if_there_was_something(&mut empty());
    pages_are_sorted_and_limited(&mut empty());
}

#[test]
fn memory_repository_keeps_the_contract() {
    check_contract(MemoryRepository::default);
}

fn finds_what_was_saved(repo: &mut dyn ProductRepository) {
    assert_eq!(repo.find(1), None);
    repo.save(new(1, "tea")).unwrap();
    repo.save(new(2, "cup")).unwrap();
    assert_eq!(repo.find(1).unwrap().name, "tea");
    assert_eq!(repo.find(3), None);
}

fn every_save_adds_one_to_the_version(repo: &mut dyn ProductRepository) {
    let first = repo.save(new(1, "tea")).unwrap();
    assert_eq!(first.version, 1);
    // The result can be changed and saved again, without another `find`.
    let second = repo.save(Product { name: "green tea".into(), ..first }).unwrap();
    assert_eq!(second, Product { id: 1, name: "green tea".into(), version: 2 });
    assert_eq!(repo.find(1), Some(second));
}

fn an_old_version_is_a_conflict(repo: &mut dyn ProductRepository) {
    let old = repo.save(new(1, "tea")).unwrap();
    let current = repo.save(Product { name: "green tea".into(), ..old.clone() }).unwrap();
    // Two people opened version 1. The second one to save must not win.
    assert_eq!(repo.save(Product { name: "black tea".into(), ..old }), Err(Conflict));
    assert_eq!(repo.save(new(1, "new tea")), Err(Conflict));
    assert_eq!(repo.find(1), Some(current), "a conflict changes nothing");
    // Somebody else removed it, or it never existed.
    assert_eq!(repo.save(Product { version: 1, ..new(2, "cup") }), Err(Conflict));
    assert_eq!(repo.find(2), None);
}

fn remove_says_if_there_was_something(repo: &mut dyn ProductRepository) {
    repo.save(new(1, "tea")).unwrap();
    assert!(!repo.remove(2));
    assert!(repo.remove(1));
    assert_eq!(repo.find(1), None);
    assert!(!repo.remove(1));
}

fn pages_are_sorted_and_limited(repo: &mut dyn ProductRepository) {
    for id in [30, 10, 40, 20] {
        repo.save(new(id, "x")).unwrap();
    }
    let ids = |after, limit| repo.page(after, limit).iter().map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(ids(0, 10), [10, 20, 30, 40]);
    assert_eq!(ids(0, 2), [10, 20]);
    assert_eq!(ids(20, 2), [30, 40], "20 was on the previous page");
    assert!(ids(40, 2).is_empty());
}
