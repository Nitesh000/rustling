// zero_copy_parser: Reading HTTP without copying
//
// Fast parsers don't copy text. They return small views into the input: the
// method, the path and each header are all `&str` slices of the bytes that
// came from the network. Lifetimes make sure that nobody uses these views
// after the input is gone, which is a classic security hole in C.
//
// A request looks like this. Every line ends with \r\n, and an empty line
// separates the headers from the body:
//
//     GET /search?q=rust&page=2 HTTP/1.1
//     Host: example.org
//     Accept:  text/html
//
//     the body, which may be empty
//
// `Cursor` is the usual helper for this job. It remembers which part of the
// input is still unread, and cuts pieces off the front.
//
// YOUR TASK: write `until`, `parse` and `header`. Make no `String`: the tests
// check that every piece lies inside the input.
//
// Check it:  cargo run -- check zero_copy_parser
// Stuck?     cargo run -- hint zero_copy_parser

pub struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Cursor<'a> {
        Cursor { rest: input }
    }

    /// Returns everything before the next `separator` and moves behind it.
    /// If there is none, it returns None and the cursor stays where it is.
    // TODO: the tests use a piece and the cursor at the same time. Which
    // lifetime does the result need?
    pub fn until(&mut self, separator: &str) -> Option<&str> {
        todo!("look for {separator:?} in {:?}", self.rest)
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

/// Reads a request.
pub fn parse(input: &str) -> Result<Request<'_>, ParseError> {
    // TODO
    todo!("parse {input:?}")
}

impl<'a> Request<'a> {
    /// The value of the first header with this name. Big and small letters
    /// don't matter in header names: see `eq_ignore_ascii_case`.
    pub fn header(&self, name: &str) -> Option<&'a str> {
        // TODO
        todo!("find {name} in {:?}", self.headers)
    }
}
