use std::collections::HashMap;

use macro_repetition::{map, text_enum};

mod http {
    macro_repetition::text_enum! {
        /// What a request wants to do.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Method {
            Get => "GET",
            Post => "POST",
            Delete => "DELETE",
        }
    }
}
use http::Method;

// Private, a single variant, and no comma at the end.
text_enum! {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Currency { Euro => "EUR" }
}

#[test]
fn maps_of_any_size() {
    let ages = map! { "ana" => 31, "ben" => 28, };
    assert_eq!(ages, HashMap::from([("ana", 31), ("ben", 28)]));
    let one = map! { 1 + 1 => "two" };
    assert_eq!(one[&2], "two");
    let empty: HashMap<u8, u8> = map! {};
    assert!(empty.is_empty());
}

#[test]
fn all_lists_the_variants_in_order() {
    let all: &[Method] = Method::ALL;
    assert_eq!(all, [Method::Get, Method::Post, Method::Delete]);
    assert_eq!(Currency::ALL.len(), 1);
}

#[test]
fn every_variant_has_its_text() {
    assert_eq!(Method::Get.as_str(), "GET");
    assert_eq!(Method::Delete.as_str(), "DELETE");
    assert_eq!(Currency::Euro.as_str(), "EUR");
}

#[test]
fn parse_is_the_opposite_of_as_str() {
    for &method in Method::ALL {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
    assert_eq!(Method::parse("PATCH"), None);
    assert_eq!(Method::parse("Get"), None, "the text counts, not the name of the variant");
    assert_eq!(Currency::parse("EUR"), Some(Currency::Euro));
}
