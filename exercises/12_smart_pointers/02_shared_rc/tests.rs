use shared_rc::{Catalog, open_shops};
use std::collections::HashMap;

fn catalog() -> Catalog {
    Catalog { prices: HashMap::from([("lamp".to_string(), 2500)]) }
}

#[test]
fn all_shops_see_the_prices() {
    let shops = open_shops(catalog(), &["North", "South"]);
    assert_eq!(shops.len(), 2);
    assert_eq!(shops[0].name, "North");
    assert_eq!(shops[1].name, "South");
    assert!(shops.iter().all(|shop| shop.catalog().prices["lamp"] == 2500));
}

#[test]
fn there_is_only_one_catalog_in_memory() {
    let shops = open_shops(catalog(), &["North", "South"]);
    let branch = shops[0].open_branch("Harbor");
    assert!(std::ptr::eq(shops[0].catalog(), shops[1].catalog()), "the shops must share one catalog, not have a copy each");
    assert!(std::ptr::eq(shops[0].catalog(), branch.catalog()), "a branch shares it too");
}

#[test]
fn the_number_of_shops_goes_up_and_down() {
    let mut shops = open_shops(catalog(), &["North", "South"]);
    assert_eq!(shops[0].shops_with_this_catalog(), 2, "does somebody else still hold the catalog?");
    let branch = shops[0].open_branch("Harbor");
    assert_eq!(branch.shops_with_this_catalog(), 3);
    shops.clear();
    assert_eq!(branch.shops_with_this_catalog(), 1);
}

#[test]
fn only_the_last_shop_returns_the_catalog() {
    let mut shops = open_shops(catalog(), &["North", "South", "Harbor"]);
    assert!(shops.remove(1).close().is_none(), "two shops still need it");
    assert!(shops.remove(0).close().is_none(), "one shop still needs it");
    let catalog = shops.remove(0).close().expect("this was the last shop");
    assert_eq!(catalog.prices["lamp"], 2500);
}

#[test]
fn a_catalog_without_shops_is_fine() {
    assert!(open_shops(catalog(), &[]).is_empty());
}
