// builders: Many options, few of them needed
//
// A function with nine parameters is hard to call: what was the third `true`?
// Rust has no default values for parameters. The usual answer is a builder:
//
//     let server = Server::builder("127.0.0.1")
//         .port(8080)
//         .max_connections(500)
//         .build()?;
//
// Every method takes the builder, changes one thing and returns it. `build`
// checks everything in one place. After it, a `Server` that exists is valid.
//
// YOUR TASK: write the builder. The rules are at the methods.
//
// Check it:  cargo run -- check builders
// Stuck?     cargo run -- hint builders

use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct Server {
    host: String,
    port: u16,
    max_connections: usize,
    timeout: Duration,
    tls: Option<Tls>,
    admins: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tls {
    pub certificate: String,
    pub key: String,
}

#[derive(Debug, PartialEq)]
pub enum BuildError {
    EmptyHost,
    NoConnections,
    /// Admins may only log in over an encrypted connection.
    AdminsNeedTls,
}

impl Server {
    /// What is always needed is a parameter here, so nobody can forget it.
    /// Defaults: port 80, or 443 with TLS. 100 connections. 30 seconds timeout.
    pub fn builder(host: impl Into<String>) -> ServerBuilder {
        // TODO
        todo!("start a builder for {}", host.into())
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn max_connections(&self) -> usize {
        self.max_connections
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    pub fn tls(&self) -> Option<&Tls> {
        self.tls.as_ref()
    }

    pub fn admins(&self) -> &[String] {
        &self.admins
    }
}

#[derive(Debug, Clone)]
pub struct ServerBuilder {
    // TODO: what does the builder have to remember?
}

impl ServerBuilder {
    pub fn port(self, port: u16) -> Self {
        // TODO: this wins over both defaults, no matter in which order the
        // methods are called.
        todo!("use port {port}")
    }

    pub fn max_connections(self, max: usize) -> Self {
        // TODO: 0 is an error, but `build` reports it.
        todo!("allow {max} connections")
    }

    pub fn timeout(self, timeout: Duration) -> Self {
        // TODO
        todo!("use {timeout:?}")
    }

    /// The two belong together, so there is only one method for both.
    pub fn tls(self, certificate: impl Into<String>, key: impl Into<String>) -> Self {
        // TODO
        todo!("use {} and {}", certificate.into(), key.into())
    }

    /// Can be called several times. Every call adds one admin.
    pub fn admin(self, name: impl Into<String>) -> Self {
        // TODO
        todo!("add {}", name.into())
    }

    /// Checks the rules in the order of `BuildError`. A host of only spaces
    /// counts as empty.
    pub fn build(self) -> Result<Server, BuildError> {
        // TODO
        todo!()
    }
}
