use std::cell::Cell;
use std::fmt::Debug;

use attribute_macro::retry;

/// Fails until it has been called `good_at` times.
struct Server {
    calls: Cell<u32>,
    good_at: u32,
}

impl Server {
    fn new(good_at: u32) -> Server {
        Server { calls: Cell::new(0), good_at }
    }

    fn answer(&self) -> Result<&'static str, String> {
        self.calls.set(self.calls.get() + 1);
        if self.calls.get() >= self.good_at { Ok("data") } else { Err(format!("try {}", self.calls.get())) }
    }
}

#[retry(3)]
fn simple(server: &Server) -> Result<&'static str, String> {
    server.answer()
}

#[retry(3)]
fn with_question_mark(server: &Server) -> Result<usize, String> {
    let data = server.answer()?;
    Ok(data.len())
}

#[retry(3)]
fn with_return(server: &Server) -> Result<(), String> {
    if let Err(err) = server.answer() {
        return Err(err);
    }
    Ok(())
}

#[test]
fn success_needs_one_try() {
    let server = Server::new(1);
    assert_eq!(simple(&server), Ok("data"));
    assert_eq!(server.calls.get(), 1, "don't try again after an Ok");
}

#[test]
fn tries_again_after_an_error() {
    let server = Server::new(3);
    assert_eq!(simple(&server), Ok("data"));
    assert_eq!(server.calls.get(), 3);
}

#[test]
fn gives_up_and_returns_the_last_error() {
    let server = Server::new(99);
    assert_eq!(simple(&server), Err("try 3".to_string()));
    assert_eq!(server.calls.get(), 3, "#[retry(3)] means three tries in total");
}

#[test]
fn a_question_mark_leaves_only_the_current_try() {
    assert_eq!(with_question_mark(&Server::new(2)), Ok(4), "`?` ended the whole function");
}

#[test]
fn a_return_leaves_only_the_current_try() {
    assert_eq!(with_return(&Server::new(2)), Ok(()), "`return` ended the whole function");
}

struct Client {
    tries: Vec<u32>,
}

impl Client {
    /// Methods, `&mut`, generics and `where` have to survive.
    #[retry(4)]
    pub fn send<T>(&mut self, message: T) -> Result<String, usize>
    where
        T: Debug,
    {
        self.tries.push(1);
        if self.tries.len() < 4 { Err(self.tries.len()) } else { Ok(format!("{message:?}")) }
    }
}

#[test]
fn methods_and_generics_work() {
    let mut client = Client { tries: vec![] };
    assert_eq!(client.send("hi"), Ok("\"hi\"".to_string()));
    assert_eq!(client.tries.len(), 4);
}

mod inner {
    /// The visibility and this attribute have to stay.
    #[attribute_macro::retry(1)]
    #[allow(clippy::unnecessary_wraps, non_snake_case)]
    pub fn oneTry(ok: bool) -> Result<(), ()> {
        if ok { Ok(()) } else { Err(()) }
    }
}

#[test]
fn one_try_is_possible() {
    assert_eq!(inner::oneTry(true), Ok(()));
    assert_eq!(inner::oneTry(false), Err(()));
}
