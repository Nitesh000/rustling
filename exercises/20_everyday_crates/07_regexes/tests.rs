use regexes::{hide_tokens, is_article, is_internal, parse_request};

#[test]
fn articles() {
    assert!(is_article("ABC-1234"));
    assert!(!is_article("AB-1234"));
}

#[test]
fn the_whole_text_must_be_an_article() {
    for bad in ["ABC-12345", "xABC-1234", "ABC-1234; DROP TABLE", "ABC-1234\n", " ABC-1234"] {
        assert!(!is_article(bad), "{bad:?} only CONTAINS an article number");
    }
}

#[test]
fn an_article_has_ascii_digits() {
    assert!(!is_article("ABC-١٢٣٤"), "\\d matches the digits of every script. Our printers only know 0-9");
}

#[test]
fn internal_hosts() {
    assert!(is_internal("db-1.corp.example"));
    assert!(!is_internal("corp.example"));
    assert!(!is_internal("evil.example"));
}

#[test]
fn a_dot_in_a_pattern_is_any_character() {
    for bad in ["evil-corp.example", "db.corpxexample"] {
        assert!(!is_internal(bad), "{bad} belongs to somebody else");
    }
}

#[test]
fn hides_a_token() {
    assert_eq!(hide_tokens("GET /a?token=s3cret"), "GET /a?token=***");
    assert_eq!(hide_tokens("nothing to hide"), "nothing to hide");
}

#[test]
fn hides_only_the_token() {
    assert_eq!(
        hide_tokens("GET /a?token=s3cret&page=2 200 user=ada"),
        "GET /a?token=***&page=2 200 user=ada",
        "the rest of the line is what we need to find a problem"
    );
    assert_eq!(hide_tokens("\"/a?token=x\" -> \"/b?token=y\""), "\"/a?token=***\" -> \"/b?token=***\"");
}

#[test]
fn requests() {
    assert_eq!(parse_request("GET /index.html 200 12ms"), Some(("/index.html", 200)));
    assert_eq!(parse_request("DELETE /users/7 404 3ms"), Some(("/users/7", 404)));
    assert_eq!(parse_request("GET /index.html"), None);
}

#[test]
fn numbers_later_in_the_line_are_not_the_status() {
    assert_eq!(parse_request("GET /slow 200 1500ms 300 bytes"), Some(("/slow", 200)));
    assert_eq!(parse_request("GET /a 2000 1ms"), None, "a status has three digits, and 2000 isn't one");
}
