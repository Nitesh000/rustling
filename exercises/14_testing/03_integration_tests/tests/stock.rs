// integration_tests: Tests from the outside
//
// Every .rs file in the folder `tests` becomes a program of its own. It uses
// your crate like any other user: with `use`, and without access to private
// items. These tests show whether the parts work together.
//
// Helpers that several test files share go to `tests/common/mod.rs`. A file
// `tests/common.rs` would be treated as one more test program.
//
// All tests run at the same time. If two of them write to the same file, they
// disturb each other, and they fail only now and then. So every test gets a
// folder of its own.
//
// YOUR TASK: the crate keeps the stock of a shop in a file. Finish the helper in
// tests/common/mod.rs, then write tests that find the bug in each of our broken
// versions. Many of these bugs show only after the file is opened again.
//
// Check it:  cargo run -- check integration_tests
// Stuck?     cargo run -- hint integration_tests

mod common;

use common::Shop;

#[test]
fn a_new_shop_is_empty() {
    let shop = Shop::new();
    assert_eq!(shop.open().count("apple"), 0);
}

// TODO: more tests
