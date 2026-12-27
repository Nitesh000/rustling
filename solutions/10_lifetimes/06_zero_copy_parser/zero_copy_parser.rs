// zero_copy_parser: Reading HTTP without copying (one possible solution)

pub struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Cursor<'a> {
        Cursor { rest: input }
    }

    /// Returns everything before the next `separator` and moves behind it.
    /// If there is none, it returns None and the cursor stays where it is.
    // With `Option<&str>`, each piece would keep the cursor borrowed, and we
    // could never hold two pieces. `&'a str` ties it to the input instead.
    pub fn until(&mut self, separator: &str) -> Option<&'a str> {
        let (piece, rest) = self.rest.split_once(separator)?;
        self.rest = rest;
        Some(piece)
    }

    /// Everything that is still unread.
    pub fn rest(&self) -> &'a str {
        self.rest
    }
}

#[derive(Debug, PartialEq)]
pub struct Request<'a> {
    pub method: &'a str,
    /// Without the query: "/search".
    pub path: &'a str,
    /// The pairs after the `?`. A pair without `=` has an empty value. Empty
    /// pairs, as in "a=1&&b=2", are left out.
    pub query: Vec<(&'a str, &'a str)>,
    /// Name and value, in the order of the request. Spaces around the value
    /// are removed.
    pub headers: Vec<(&'a str, &'a str)>,
    pub body: &'a str,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// The first line isn't exactly "METHOD /path HTTP/1.1": three parts with
    /// one space between them, a method that isn't empty, a path that starts
    /// with `/`, and this version.
    BadRequestLine,
    /// A header without `:`, with an empty name, or with a space in the name.
    /// The first header is number 1.
    BadHeader(usize),
    /// The input ends before the empty line after the headers.
    Incomplete,
}

/// "a=1&b" becomes [("a", "1"), ("b", "")].
fn parse_query(query: &str) -> Vec<(&str, &str)> {
    let mut pairs = Vec::new();
    for pair in query.split('&') {
        if !pair.is_empty() {
            pairs.push(pair.split_once('=').unwrap_or((pair, "")));
        }
    }
    pairs
}

/// Method and target, for example "GET" and "/search?q=rust".
fn parse_request_line(line: &str) -> Option<(&str, &str)> {
    let mut line = Cursor::new(line);
    let method = line.until(" ")?;
    let target = line.until(" ")?;
    let valid = !method.is_empty() && target.starts_with('/') && line.rest() == "HTTP/1.1";
    valid.then_some((method, target))
}

fn parse_header(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once(':')?;
    // Servers that accept "Host : x" have been attacked through it, because
    // other servers read the same line in another way.
    let valid = !name.is_empty() && !name.contains(' ');
    valid.then_some((name, value.trim()))
}

/// Reads a request.
pub fn parse(input: &str) -> Result<Request<'_>, ParseError> {
    let mut cursor = Cursor::new(input);
    let line = cursor.until("\r\n").ok_or(ParseError::Incomplete)?;
    let (method, target) = parse_request_line(line).ok_or(ParseError::BadRequestLine)?;
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    let mut headers = Vec::new();
    loop {
        let line = cursor.until("\r\n").ok_or(ParseError::Incomplete)?;
        if line.is_empty() {
            break;
        }
        headers.push(parse_header(line).ok_or(ParseError::BadHeader(headers.len() + 1))?);
    }
    Ok(Request { method, path, query: parse_query(query), headers, body: cursor.rest() })
}

impl<'a> Request<'a> {
    /// The value of the first header with this name. Big and small letters
    /// don't matter in header names: see `eq_ignore_ascii_case`.
    pub fn header(&self, name: &str) -> Option<&'a str> {
        for (key, value) in &self.headers {
            if key.eq_ignore_ascii_case(name) {
                return Some(value);
            }
        }
        None
    }
}
