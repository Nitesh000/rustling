// builders: Many options, few of them needed (one possible solution)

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
        ServerBuilder {
            host: host.into(),
            port: None,
            max_connections: 100,
            timeout: Duration::from_secs(30),
            tls: None,
            admins: Vec::new(),
        }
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
    host: String,
    // `None` means "not chosen". The default depends on TLS, and that can still
    // change until `build`.
    port: Option<u16>,
    max_connections: usize,
    timeout: Duration,
    tls: Option<Tls>,
    admins: Vec<String>,
}

impl ServerBuilder {
    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn max_connections(mut self, max: usize) -> Self {
        self.max_connections = max;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The two belong together, so there is only one method for both.
    pub fn tls(mut self, certificate: impl Into<String>, key: impl Into<String>) -> Self {
        self.tls = Some(Tls { certificate: certificate.into(), key: key.into() });
        self
    }

    /// Can be called several times. Every call adds one admin.
    pub fn admin(mut self, name: impl Into<String>) -> Self {
        self.admins.push(name.into());
        self
    }

    /// Checks the rules in the order of `BuildError`. A host of only spaces
    /// counts as empty.
    pub fn build(self) -> Result<Server, BuildError> {
        // Rules about several options can only be checked here, because the
        // methods may be called in any order.
        if self.host.trim().is_empty() {
            return Err(BuildError::EmptyHost);
        }
        if self.max_connections == 0 {
            return Err(BuildError::NoConnections);
        }
        if !self.admins.is_empty() && self.tls.is_none() {
            return Err(BuildError::AdminsNeedTls);
        }
        let default_port = if self.tls.is_some() { 443 } else { 80 };
        Ok(Server {
            host: self.host,
            port: self.port.unwrap_or(default_port),
            max_connections: self.max_connections,
            timeout: self.timeout,
            tls: self.tls,
            admins: self.admins,
        })
    }
}
