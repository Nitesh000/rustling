use args_env::Config;

fn parse(line: &str) -> Result<Config, String> {
    Config::parse(line.split(' ').map(String::from), |_| None)
}

fn parse_with_port(line: &str, port: &str) -> Result<Config, String> {
    Config::parse(line.split(' ').map(String::from), |name| {
        (name == "PORT").then(|| port.to_string())
    })
}

fn error(result: Result<Config, String>) -> String {
    result.expect_err("this should be an error")
}

#[test]
fn defaults() {
    let config = Config { port: 3000, verbose: false, folder: ".".into() };
    assert_eq!(parse("serve"), Ok(config), "the first word is the name of the program");
}

#[test]
fn both_ways_to_write_the_port() {
    assert_eq!(parse("serve --port 8080").unwrap().port, 8080);
    assert_eq!(parse("serve --port=8080").unwrap().port, 8080);
}

#[test]
fn the_order_does_not_matter() {
    let config = Config { port: 80, verbose: true, folder: "public".into() };
    assert_eq!(parse("serve public --verbose --port 80").unwrap(), config);
    assert_eq!(parse("serve --port 80 --verbose public").unwrap(), config);
}

#[test]
fn the_command_line_wins_over_the_environment() {
    assert_eq!(parse_with_port("serve", "9000").unwrap().port, 9000);
    assert_eq!(parse_with_port("serve --port 8080", "9000").unwrap().port, 8080);
}

#[test]
fn a_bad_variable_is_not_ignored() {
    let message = error(parse_with_port("serve", "http"));
    assert!(
        message.contains("PORT") && message.contains("http"),
        "name the variable and its value, or people will search for hours: {message:?}",
    );
}

#[test]
fn a_bad_port_is_named() {
    for line in ["serve --port abc", "serve --port=abc"] {
        let message = error(parse(line));
        assert!(message.contains("--port") && message.contains("abc"), "{message:?}");
    }
    assert!(error(parse("serve --port 70000")).contains("70000"), "a port is at most 65535");
}

#[test]
fn a_missing_value_is_an_error() {
    assert!(error(parse("serve --port")).contains("--port"));
}

#[test]
fn unknown_arguments_are_errors() {
    assert!(error(parse("serve --prot 80")).contains("--prot"), "a typo must not be ignored");
    assert!(error(parse("serve -v")).contains("-v"));
    assert!(error(parse("serve --portable")).contains("--portable"));
}

#[test]
fn a_second_folder_is_an_error() {
    assert!(error(parse("serve public private")).contains("private"));
}
