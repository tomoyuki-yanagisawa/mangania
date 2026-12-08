//! Command-line parsing and the non-GUI commands.

pub mod check;
pub mod export;
pub mod list;

mod pages;

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args as ClapArgs, Parser, Subcommand};

use crate::export::DEFAULT_EXPORT_NAME;

pub use pages::Pages;

#[derive(Debug, Parser)]
#[command(
    name = "mangania-cli",
    version,
    about = "Inspect and export MangaNia archives"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand, PartialEq, Eq)]
pub enum Command {
    /// Print indexed pages in display order.
    List {
        /// Archive or image directory.
        archive: PathBuf,
    },
    /// Decode every page and report errors.
    Check {
        /// Archive or image directory.
        archive: PathBuf,
    },
    /// Write pages as image files with their original bytes.
    Export(ExportArgs),
}

#[derive(Debug, ClapArgs, PartialEq, Eq)]
pub struct ExportArgs {
    /// Archive or image directory.
    pub archive: PathBuf,
    /// Output directory.
    #[arg(long)]
    pub out: PathBuf,
    /// Pages to export: N or N-M (1-based). Defaults to all pages.
    #[arg(long, value_parser = Pages::parse)]
    pub pages: Option<Pages>,
    /// Output name template.
    #[arg(long, default_value = DEFAULT_EXPORT_NAME)]
    pub name: String,
    /// Overwrite existing files.
    #[arg(long)]
    pub force: bool,
}

impl ExportArgs {
    /// The requested pages, or every page when `--pages` is omitted.
    pub fn pages(&self) -> Pages {
        self.pages.unwrap_or_else(Pages::all)
    }
}

/// Parses arguments for tests and the CLI binary.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Command, clap::Error> {
    Cli::try_parse_from(std::iter::once(OsString::from("mangania-cli")).chain(args))
        .map(|cli| cli.command)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn the_cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
