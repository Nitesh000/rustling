use std::path::PathBuf;

use clap::error::ErrorKind;
use subcommands::{Cli, Command, Compression, ServerCommand, parse};

fn ok(line: &str) -> Cli {
    let args: Vec<&str> = line.split_whitespace().collect();
    parse(&args).unwrap_or_else(|e| panic!("`backup {line}` is valid, but clap says:\n{e}"))
}

fn error(line: &str) -> clap::Error {
    let args: Vec<&str> = line.split_whitespace().collect();
    parse(&args).expect_err("this command line must be refused")
}

#[test]
fn create_with_defaults() {
    let want = Command::Create { name: "photos".into(), compress: Compression::Gzip, exclude: vec![] };
    assert_eq!(ok("create photos"), Cli { store: PathBuf::from("./backups"), command: want });
}

#[test]
fn create_with_options() {
    let want = Command::Create {
        name: "photos".into(),
        compress: Compression::Zstd,
        exclude: vec!["tmp".into(), "cache".into()],
    };
    assert_eq!(ok("create photos --compress zstd --exclude tmp --exclude cache").command, want);
}

#[test]
fn an_unknown_word_lists_the_possible_ones() {
    let e = error("create photos --compress zip");
    assert_eq!(e.kind(), ErrorKind::InvalidValue);
    assert!(e.to_string().contains("none, gzip, zstd"), "{e}");
}

#[test]
fn restore_needs_a_target() {
    let want = Command::Restore { name: "photos".into(), to: PathBuf::from("/home/ada") };
    assert_eq!(ok("restore photos --to /home/ada").command, want);
    assert_eq!(error("restore photos").kind(), ErrorKind::MissingRequiredArgument, "--to has no default");
}

#[test]
fn nested_commands() {
    let want = ServerCommand::Add { name: "home".into(), address: [10, 0, 0, 5].into() };
    assert_eq!(ok("server add home 10.0.0.5").command, Command::Server(want));
    assert_eq!(ok("server remove home").command, Command::Server(ServerCommand::Remove { name: "home".into() }));
    assert_eq!(error("server add home 10.0.0.999").kind(), ErrorKind::ValueValidation, "that isn't an IP address");
}

#[test]
fn the_store_can_stand_anywhere() {
    let want = Cli { store: PathBuf::from("/mnt/usb"), command: Command::List };
    assert_eq!(ok("--store /mnt/usb list"), want);
    assert_eq!(ok("list --store /mnt/usb"), want, "people add options at the end of the line");
    assert_eq!(ok("server --store /mnt/usb remove x").store, PathBuf::from("/mnt/usb"));
}

#[test]
fn options_belong_to_their_command() {
    assert_eq!(error("list --to /home/ada").kind(), ErrorKind::UnknownArgument);
    assert_eq!(error("delete photos").kind(), ErrorKind::InvalidSubcommand);
}

#[test]
fn no_command_shows_the_help() {
    let e = error("");
    assert_eq!(e.kind(), ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
    assert!(e.to_string().contains("restore"), "the help lists the commands: {e}");
}
