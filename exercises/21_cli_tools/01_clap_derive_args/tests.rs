use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use clap_derive_args::Cli;

fn parse(args: &str) -> Cli {
    let args = format!("thumbs {args}");
    Cli::try_parse_from(args.split_whitespace()).unwrap_or_else(|e| panic!("`{args}` is valid, but clap says:\n{e}"))
}

fn error(args: &str) -> clap::Error {
    let args = format!("thumbs {args}");
    match Cli::try_parse_from(args.split_whitespace()) {
        Ok(cli) => panic!("`{args}` must be refused, but gives {cli:?}"),
        Err(e) => e,
    }
}

#[test]
fn only_files_uses_the_defaults() {
    let cli = parse("a.jpg b.jpg");
    assert_eq!(cli.files, [PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]);
    assert_eq!(cli.out, PathBuf::from("thumbs"));
    assert_eq!((cli.width, cli.verbose, cli.quiet), (320, 0, false));
}

#[test]
fn long_and_short_names() {
    let cli = parse("--out small --width 100 --quiet a.jpg");
    assert_eq!((cli.out, cli.width, cli.quiet), (PathBuf::from("small"), 100, true));
    let cli = parse("a.jpg -o small -w100 -q");
    assert_eq!((cli.out, cli.width, cli.quiet), (PathBuf::from("small"), 100, true));
}

#[test]
fn verbose_can_be_repeated() {
    assert_eq!(parse("-v a.jpg").verbose, 1);
    assert_eq!(parse("-vv a.jpg --verbose").verbose, 3);
}

#[test]
fn zero_files_are_an_error() {
    assert_eq!(error("").kind(), ErrorKind::MissingRequiredArgument, "a Vec may be empty unless you say `required`");
}

#[test]
fn silly_widths_are_refused() {
    for width in ["0", "4097", "-1", "wide"] {
        let e = error(&format!("a.jpg --width={width}"));
        assert_eq!(e.kind(), ErrorKind::ValueValidation, "--width={width}");
        assert!(e.to_string().contains("--width"), "the message must name the option: {e}");
    }
    assert_eq!(parse("a.jpg -w 1").width, 1);
    assert_eq!(parse("a.jpg -w 4096").width, 4096);
}

#[test]
fn quiet_and_verbose_contradict_each_other() {
    assert_eq!(error("a.jpg -q -v").kind(), ErrorKind::ArgumentConflict);
}

#[test]
fn the_key_comes_from_the_environment_and_stays_secret() {
    assert_eq!(parse("a.jpg --api-key abc").api_key.as_deref(), Some("abc"));
    let cmd = Cli::command();
    let arg = cmd.get_arguments().find(|a| a.get_id() == "api_key").expect("the argument api_key");
    assert_eq!(arg.get_env().and_then(|v| v.to_str()), Some("THUMBS_API_KEY"));
    assert!(arg.is_hide_env_values_set(), "`thumbs --help` prints the value of the variable. People paste that into tickets");
}

#[test]
fn the_definition_makes_sense() {
    // clap checks many mistakes only when the program runs. Every tool should
    // have this test.
    Cli::command().debug_assert();
}
