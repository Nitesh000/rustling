use secrets_config::Config;

const URL: &str = "postgres://shop:hunter2@db/shop";
const KEY: &str = "sk-live-5f2a";

fn load(vars: &[(&str, &str)]) -> Result<Config, Vec<String>> {
    Config::load(|name| {
        vars.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.to_string())
    })
}

fn problems(vars: &[(&str, &str)]) -> Vec<String> {
    match load(vars) {
        Ok(_) => panic!("{vars:?} should be refused"),
        Err(list) => list,
    }
}

#[test]
fn a_complete_configuration() {
    let c = load(&[("PORT", "9000"), ("DATABASE_URL", URL), ("API_KEY", KEY)]).unwrap();
    assert_eq!((c.port(), c.database_url(), c.api_key()), (9000, URL, KEY));
    let c = load(&[("DATABASE_URL", URL), ("API_KEY", KEY)]).unwrap();
    assert_eq!(c.port(), 8080, "the default port");
}

#[test]
fn all_problems_at_once() {
    let list = problems(&[("PORT", "http")]);
    assert_eq!(
        list.len(),
        3,
        "one message per problem, so that one look is enough: {list:?}"
    );
    for (message, name) in list.iter().zip(["PORT", "DATABASE_URL", "API_KEY"]) {
        assert!(
            message.contains(name),
            "{message:?} doesn't say that it is about {name}"
        );
    }
}

#[test]
fn no_default_for_a_secret() {
    let list = problems(&[("DATABASE_URL", URL)]);
    assert_eq!(list.len(), 1);
    assert!(list[0].contains("API_KEY"), "{list:?}");
    assert_eq!(
        problems(&[("DATABASE_URL", ""), ("API_KEY", "")]).len(),
        2,
        "an empty value counts as missing"
    );
}

#[test]
fn debug_shows_the_port_but_no_secret() {
    let c = load(&[("DATABASE_URL", URL), ("API_KEY", KEY)]).unwrap();
    let text = format!("{c:?}");
    assert!(
        text.contains("8080"),
        "the harmless settings are useful in a log: {text}"
    );
    assert!(
        !text.contains("hunter2") && !text.contains(KEY),
        "{{:?}} prints a secret: {text}"
    );
}

#[test]
fn messages_do_not_quote_secrets() {
    // A typo in the first part, the password is still correct.
    let list = problems(&[
        ("DATABASE_URL", "postgre://shop:hunter2@db/shop"),
        ("API_KEY", KEY),
    ]);
    let text = list.join("\n");
    assert!(text.contains("DATABASE_URL"));
    assert!(
        !text.contains("hunter2"),
        "start-up errors are logged too, and this one contains the password: {text}"
    );
}

#[test]
fn secrets_from_files() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    };
    let (url, key) = (
        write("url", &format!("{URL}\n")),
        write("key", &format!("{KEY}\r\n")),
    );
    let c = load(&[("DATABASE_URL_FILE", &url), ("API_KEY_FILE", &key)]).unwrap();
    assert_eq!(
        (c.database_url(), c.api_key()),
        (URL, KEY),
        "without the line break at the end"
    );

    let c = load(&[
        ("DATABASE_URL", URL),
        ("API_KEY", "direct"),
        ("API_KEY_FILE", &key),
    ])
    .unwrap();
    assert_eq!(
        c.api_key(),
        "direct",
        "the variable itself wins over the file"
    );

    let empty = write("empty", "\n");
    let list = problems(&[
        ("DATABASE_URL_FILE", "/no/such/file"),
        ("API_KEY_FILE", &empty),
    ]);
    assert_eq!(list.len(), 2, "a missing file and an empty one: {list:?}");
    assert!(
        list[0].contains("DATABASE_URL_FILE"),
        "name the variable that is wrong: {list:?}"
    );
}
