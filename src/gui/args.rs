use std::ffi::OsString;
use std::path::PathBuf;

use clap::Parser;

/// Arguments for the GUI executable.
#[derive(Debug, Parser, PartialEq, Eq)]
#[command(
    name = "mangania",
    version,
    about = "View ZIP/CBZ archives and image folders"
)]
pub struct Args {
    /// Archive or image directory to open.
    pub path: Option<PathBuf>,
}

/// Parses arguments for tests and the GUI binary.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args, clap::Error> {
    Args::try_parse_from(std::iter::once(OsString::from("mangania")).chain(args))
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use clap::error::ErrorKind;

    use super::{Args, parse};
    use std::ffi::OsString;

    fn parse_args(values: &[&str]) -> Result<Args, clap::Error> {
        parse(values.iter().map(|value| OsString::from(*value)))
    }

    #[test]
    fn the_cli_definition_is_valid() {
        Args::command().debug_assert();
    }

    #[test]
    fn parses_a_path() {
        let args = parse_args(&["book.zip"]).unwrap();
        assert_eq!(args.path, Some("book.zip".into()));
    }

    #[test]
    fn opens_without_arguments() {
        let args = parse_args(&[]).unwrap();
        assert_eq!(args.path, None);
    }

    #[test]
    fn rejects_the_removed_prefetch_option() {
        assert!(parse_args(&["--prefetch", "4", "book.zip"]).is_err());
    }

    #[test]
    fn rejects_a_second_path() {
        assert!(parse_args(&["a.zip", "b.zip"]).is_err());
    }

    #[test]
    fn parses_help() {
        let error = parse_args(&["--help"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
    }
}
