use std::path::Path;

use figment::Jail;
use layered_config::{Config, Flags, load};

const FILE: &str = "log_level = \"warn\"\n[server]\nport = 7000\n";

/// Runs a test in an empty folder, with its own environment variables.
fn jail(vars: &[(&str, &str)], test: impl FnOnce(&Flags) -> Result<(), figment::Error>) {
    Jail::expect_with(|jail| {
        jail.create_file("shop.toml", FILE)?;
        for (key, value) in vars {
            jail.set_env(key, value);
        }
        test(&Flags { config: Some(Path::new("shop.toml")), port: None })
    });
}

#[test]
fn defaults_are_enough() {
    jail(&[], |_| {
        let config = load(&Flags::default()).expect("no file, no variables and no flags are fine");
        assert_eq!(config, Config::default());
        Ok(())
    });
}

#[test]
fn the_file_beats_the_defaults() {
    jail(&[], |flags| {
        let config = load(flags).expect("a file without any flags is fine");
        assert_eq!((config.log_level.as_str(), config.server.port), ("warn", 7000));
        assert_eq!(config.server.host, "127.0.0.1", "the file says nothing about the host, so the default stays");
        Ok(())
    });
}

#[test]
fn the_environment_beats_the_file() {
    jail(&[("SHOP_LOG_LEVEL", "debug")], |flags| {
        let config = load(&Flags { port: Some(1), ..*flags })?;
        assert_eq!(config.log_level, "debug", "the file says \"warn\", but SHOP_LOG_LEVEL must win");
        Ok(())
    });
}

#[test]
fn two_underscores_go_one_level_deeper() {
    jail(&[("SHOP_SERVER__PORT", "9000"), ("SHOP_SERVER__HOST", "0.0.0.0")], |flags| {
        let config = load(flags)?;
        assert_eq!((config.server.host.as_str(), config.server.port), ("0.0.0.0", 9000));
        Ok(())
    });
}

#[test]
fn the_command_line_beats_everything() {
    jail(&[("SHOP_SERVER__PORT", "9000")], |flags| {
        let config = load(&Flags { port: Some(1234), ..*flags })?;
        assert_eq!(config.server.port, 1234);
        assert_eq!(config.log_level, "warn", "--port only changes the port");
        Ok(())
    });
}

#[test]
fn a_named_file_must_exist() {
    jail(&[], |_| {
        let flags = Flags { config: Some(Path::new("shpo.toml")), port: Some(1) };
        let err = load(&flags).expect_err("a typo in the name must not start the shop with the defaults");
        assert!(err.to_string().contains("shpo.toml"), "the message must name the file: {err}");
        Ok(())
    });
}

#[test]
fn bad_values_are_errors() {
    jail(&[("SHOP_SERVER__PORT", "many")], |flags| {
        let err = load(flags).expect_err("\"many\" isn't a port").to_string();
        assert!(err.to_lowercase().contains("port"), "the message must name the setting: {err}");
        Ok(())
    });
}
