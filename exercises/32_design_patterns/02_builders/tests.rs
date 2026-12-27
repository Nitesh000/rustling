use builders::{BuildError, Server, Tls};
use std::time::Duration;

#[test]
fn defaults() {
    let server = Server::builder("localhost").build().unwrap();
    assert_eq!(server.address(), "localhost:80");
    assert_eq!(server.max_connections(), 100);
    assert_eq!(server.timeout(), Duration::from_secs(30));
    assert_eq!(server.tls(), None);
    assert!(server.admins().is_empty());
}

#[test]
fn every_option_arrives() {
    let server = Server::builder(String::from("shop.example"))
        .admin("ada")
        .timeout(Duration::from_secs(5))
        .max_connections(7)
        .port(8443)
        .tls("cert.pem", "key.pem")
        .admin("grace")
        .build()
        .unwrap();
    assert_eq!(server.address(), "shop.example:8443");
    assert_eq!(server.max_connections(), 7);
    assert_eq!(server.timeout(), Duration::from_secs(5));
    assert_eq!(server.tls(), Some(&Tls { certificate: "cert.pem".into(), key: "key.pem".into() }));
    assert_eq!(server.admins(), ["ada", "grace"], "every call of admin adds one");
}

#[test]
fn the_order_of_the_calls_does_not_matter() {
    let port = |builder: builders::ServerBuilder| builder.build().unwrap().address();
    assert_eq!(port(Server::builder("a").tls("c", "k")), "a:443", "the default port with TLS");
    assert_eq!(port(Server::builder("a").port(80).tls("c", "k")), "a:80", "somebody asked for port 80, so they get it");
    assert_eq!(port(Server::builder("a").tls("c", "k").port(80)), "a:80");
}

#[test]
fn build_checks_the_rules() {
    assert_eq!(Server::builder(" ").max_connections(0).build(), Err(BuildError::EmptyHost));
    assert_eq!(Server::builder("a").max_connections(0).admin("ada").build(), Err(BuildError::NoConnections));
    assert_eq!(Server::builder("a").admin("ada").build(), Err(BuildError::AdminsNeedTls));
}

#[test]
fn a_builder_can_be_a_template() {
    let base = Server::builder("a").max_connections(5);
    let one = base.clone().port(1).build().unwrap();
    let two = base.port(2).build().unwrap();
    assert_eq!((one.address(), two.address()), ("a:1".into(), "a:2".into()));
    assert_eq!(one.max_connections(), two.max_connections());
}
