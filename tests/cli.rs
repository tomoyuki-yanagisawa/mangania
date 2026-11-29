use std::ffi::OsString;
use std::path::PathBuf;

use mangania::cli::{Args, Command, ExportArgs, Pages, parse};

fn parse_args(values: &[&str]) -> Result<Args, String> {
    parse(values.iter().map(|value| OsString::from(*value)))
}

#[test]
fn parses_gui_path_and_prefetch() {
    let args = parse_args(&["--prefetch", "4", "book.zip"]).unwrap();
    assert_eq!(args.prefetch, Some(4));
    assert_eq!(
        args.command,
        Command::Gui {
            path: Some(PathBuf::from("book.zip"))
        }
    );
}

#[test]
fn leaves_prefetch_unset_without_the_flag() {
    let args = parse_args(&["book.zip"]).unwrap();
    assert_eq!(args.prefetch, None);
}

#[test]
fn parses_list() {
    let args = parse_args(&["list", "book.zip"]).unwrap();
    assert_eq!(
        args.command,
        Command::List {
            path: PathBuf::from("book.zip")
        }
    );
}

#[test]
fn parses_check() {
    let args = parse_args(&["check", "book.zip"]).unwrap();
    assert_eq!(
        args.command,
        Command::Check {
            path: PathBuf::from("book.zip")
        }
    );
}

#[test]
fn parses_export_defaults() {
    let args = parse_args(&["export", "book.zip", "--out", "out"]).unwrap();
    assert_eq!(
        args.command,
        Command::Export(ExportArgs {
            path: PathBuf::from("book.zip"),
            output: PathBuf::from("out"),
            pages: Pages::all(),
            name: "{book}_{page:03}".to_string(),
            force: false,
        })
    );
}

#[test]
fn parses_export_range_and_force() {
    let args = parse_args(&[
        "export", "book.zip", "--out", "out", "--pages", "2-5", "--name", "{page}", "--force",
    ])
    .unwrap();
    let Command::Export(export) = args.command else {
        panic!("not an export command");
    };
    assert_eq!(export.pages, Pages::parse("2-5").unwrap());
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
fn parses_render() {
    let args = parse_args(&["render", "book.zip", "--page", "2", "--out", "out.png"]).unwrap();
    assert_eq!(
        args.command,
        Command::Render {
            path: PathBuf::from("book.zip"),
            page: 2,
            output: PathBuf::from("out.png"),
        }
    );
}

#[test]
fn requires_render_page_and_output() {
    assert!(parse_args(&["render", "book.zip", "--page", "2"]).is_err());
    assert!(parse_args(&["render", "book.zip", "--out", "out.png"]).is_err());
}

#[test]
fn rejects_extra_gui_arguments() {
    assert!(parse_args(&["book.zip", "extra"]).is_err());
}

#[test]
fn parses_help() {
    let args = parse_args(&["export", "--help"]).unwrap();
    assert_eq!(args.command, Command::Help);
}
