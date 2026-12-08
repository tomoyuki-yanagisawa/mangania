use std::ffi::OsString;
use std::path::PathBuf;

use clap::error::ErrorKind;
use mangania::cli::{Command, ExportArgs, Pages, parse};

fn parse_args(values: &[&str]) -> Result<Command, clap::Error> {
    parse(values.iter().map(|value| OsString::from(*value)))
}

#[test]
fn parses_list() {
    let command = parse_args(&["list", "book.zip"]).unwrap();
    assert_eq!(
        command,
        Command::List {
            archive: PathBuf::from("book.zip")
        }
    );
}

#[test]
fn parses_check() {
    let command = parse_args(&["check", "book.zip"]).unwrap();
    assert_eq!(
        command,
        Command::Check {
            archive: PathBuf::from("book.zip")
        }
    );
}

#[test]
fn parses_export_defaults() {
    let command = parse_args(&["export", "book.zip", "--out", "out"]).unwrap();
    assert_eq!(
        command,
        Command::Export(ExportArgs {
            archive: PathBuf::from("book.zip"),
            out: PathBuf::from("out"),
            pages: None,
            name: "{book}_{page:03}".to_string(),
            force: false,
        })
    );
}

#[test]
fn parses_export_range_and_force() {
    let command = parse_args(&[
        "export", "book.zip", "--out", "out", "--pages", "2-5", "--name", "{page}", "--force",
    ])
    .unwrap();
    let Command::Export(export) = command else {
        panic!("not an export command");
    };
    assert_eq!(export.pages, Some(Pages::parse("2-5").unwrap()));
    assert_eq!(export.name, "{page}");
    assert!(export.force);
}

#[test]
fn requires_export_output() {
    assert!(parse_args(&["export", "book.zip"]).is_err());
    assert!(parse_args(&["export", "book.zip", "--pages", "2"]).is_err());
}

#[test]
fn rejects_an_invalid_export_range() {
    assert!(parse_args(&["export", "book.zip", "--out", "out", "--pages", "0"]).is_err());
}

#[test]
fn rejects_a_bare_path() {
    assert!(parse_args(&["book.zip"]).is_err());
}

#[test]
fn rejects_an_unknown_command() {
    assert!(parse_args(&["open", "book.zip"]).is_err());
}

#[test]
fn parses_help() {
    let error = parse_args(&["--help"]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::DisplayHelp);
}

#[test]
fn parses_subcommand_help() {
    let error = parse_args(&["export", "--help"]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::DisplayHelp);
}
