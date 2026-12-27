use zero_copy_parser::{Cursor, ParseError, parse};

const SEARCH: &str = "GET /search?q=rust&page=2 HTTP/1.1\r\n\
                      Host: example.org\r\n\
                      Accept:  text/html \r\n\
                      \r\n";

#[test]
fn the_cursor_cuts_off_pieces() {
    let mut c = Cursor::new("a, b, c");
    // Both pieces are in use while the cursor moves on.
    let first = c.until(", ");
    let second = c.until(", ");
    assert_eq!((first, second), (Some("a"), Some("b")));
    assert_eq!(c.until(", "), None);
    assert_eq!(c.rest(), "c", "without a separator the cursor stays where it is");
}

#[test]
fn pieces_live_longer_than_the_cursor() {
    let input = String::from("key: value");
    let piece = {
        let mut c = Cursor::new(&input);
        let separator = String::from(": ");
        c.until(&separator)
    };
    assert_eq!(piece, Some("key"));
}

#[test]
fn a_request_without_a_body() {
    let r = parse(SEARCH).expect("a valid request");
    assert_eq!(r.method, "GET");
    assert_eq!(r.path, "/search");
    assert_eq!(r.query, [("q", "rust"), ("page", "2")]);
    assert_eq!(r.headers, [("Host", "example.org"), ("Accept", "text/html")]);
    assert_eq!(r.body, "");
}

#[test]
fn a_request_with_a_body() {
    let r = parse("POST /notes HTTP/1.1\r\n\r\nline 1\r\n\r\nline 3").expect("a valid request");
    assert_eq!((r.method, r.path), ("POST", "/notes"));
    assert!(r.query.is_empty());
    assert!(r.headers.is_empty());
    assert_eq!(r.body, "line 1\r\n\r\nline 3", "the body can contain empty lines too");
}

#[test]
fn strange_queries() {
    let r = parse("GET /?a=1&&flag&b=x=y&c=? HTTP/1.1\r\n\r\n").expect("a valid request");
    assert_eq!(r.path, "/");
    assert_eq!(r.query, [("a", "1"), ("flag", ""), ("b", "x=y"), ("c", "?")]);
}

#[test]
fn header_values_can_contain_colons() {
    let r = parse("GET / HTTP/1.1\r\nHost: localhost:8080\r\nX-Empty:\r\n\r\n").expect("a valid request");
    assert_eq!(r.headers, [("Host", "localhost:8080"), ("X-Empty", "")]);
}

#[test]
fn finds_headers_by_name() {
    let value = {
        let r = parse(SEARCH).expect("a valid request");
        let name = String::from("HOST");
        assert_eq!(r.header("cookie"), None);
        r.header(&name)
    };
    // The request and the name are gone. The value is a part of the input.
    assert_eq!(value, Some("example.org"));
    let r = parse("GET / HTTP/1.1\r\nA: 1\r\na: 2\r\n\r\n").expect("a valid request");
    assert_eq!(r.header("a"), Some("1"), "the first one wins");
}

#[test]
fn bad_request_lines() {
    for line in [
        "",
        "GET",
        "GET /",
        "GET / HTTP/1.1 x",
        "GET  / HTTP/1.1",
        " / HTTP/1.1",
        "GET search HTTP/1.1",
        "GET / HTTP/3",
    ] {
        let input = format!("{line}\r\n\r\n");
        assert_eq!(parse(&input), Err(ParseError::BadRequestLine), "for the line {line:?}");
    }
}

#[test]
fn bad_headers() {
    for header in ["no colon", ": no name", "two words: x", "Host : x"] {
        let input = format!("GET / HTTP/1.1\r\nHost: a\r\n{header}\r\n\r\n");
        assert_eq!(parse(&input), Err(ParseError::BadHeader(2)), "for the header {header:?}");
    }
}

#[test]
fn incomplete_requests() {
    for input in ["", "GET / HT", "GET / HTTP/1.1\r\n", "GET / HTTP/1.1\r\nHost: a", "GET / HTTP/1.1\r\nHost: a\r\n"] {
        assert_eq!(
            parse(input),
            Err(ParseError::Incomplete),
            "a server has to know that it must wait for more. The input was {input:?}"
        );
    }
}

#[test]
fn nothing_is_copied() {
    let input = String::from("PUT /a?b=c HTTP/1.1\r\nHost: example.org\r\n\r\nbody");
    let r = parse(&input).expect("a valid request");
    let memory = input.as_bytes().as_ptr_range();
    let mut pieces = vec![r.method, r.path, r.body];
    for (a, b) in r.query.iter().chain(&r.headers) {
        pieces.extend([*a, *b]);
    }
    for piece in pieces {
        assert!(memory.contains(&piece.as_ptr()), "{piece:?} is a copy and not a part of the input");
    }
}
