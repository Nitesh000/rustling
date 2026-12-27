mod with_short_paths {
    use reexports::serde_json::json;
    use reexports::{Client, Error};

    #[test]
    fn sends_a_message() {
        let mut client = Client::default();
        assert_eq!(client.send(&json!({ "text": "hi" })), Ok(()));
        assert_eq!(client.send(&json!(null)), Err(Error::Empty));
        assert_eq!(client.sent, 1);
    }
}

mod with_the_prelude {
    use reexports::prelude::*;
    use reexports::serde_json::json;

    #[test]
    fn the_prelude_brings_the_trait_into_scope() {
        let mut client = Client::default();
        client.send_all(&[json!(1), json!(2)]).unwrap();
        assert_eq!(client.sent, 2);
    }
}

#[test]
fn the_modules_stay_private() {
    let source = include_str!("reexports.rs");
    let code: Vec<&str> =
        source.lines().map(str::trim).filter(|line| !line.starts_with("//")).collect();
    for module in ["client", "ext", "types"] {
        assert!(
            code.contains(&format!("mod {module};").as_str()),
            "`mod {module};` should stay private: a public module is one more path you can never change",
        );
    }
}
