//! Command-line parsing and the non-GUI commands.

pub mod check;
pub mod export;
pub mod list;
pub mod render;

mod pages;

use std::ffi::OsString;
use std::path::PathBuf;

use crate::export::DEFAULT_EXPORT_NAME;

pub use pages::Pages;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    List {
        path: PathBuf,
    },
    Check {
        path: PathBuf,
    },
    Export(ExportArgs),
    Render {
        path: PathBuf,
        page: usize,
        output: PathBuf,
    },
    Help,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExportArgs {
    pub path: PathBuf,
    pub output: PathBuf,
    pub pages: Pages,
    pub name: String,
    pub force: bool,
}

/// Parses exactly one subcommand. The GUI has its own parser in `gui::args`.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut rest = Vec::new();
    for arg in args {
        match arg.to_str() {
            Some("--help") | Some("-h") => return Ok(Command::Help),
            _ => rest.push(arg),
        }
    }

    let mut rest = rest.into_iter();
    let first = rest.next().ok_or("COMMAND is required; try --help")?;
    let name = first.to_str().ok_or("COMMAND must be UTF-8")?;
    match name {
        "list" => Ok(Command::List {
            path: one_path(rest)?,
        }),
        "check" => Ok(Command::Check {
            path: one_path(rest)?,
        }),
        "export" => Ok(Command::Export(export_args(rest)?)),
        "render" => {
            let (path, page, output) = render_args(rest)?;
            Ok(Command::Render { path, page, output })
        }
        _ => Err(format!("unknown command: {name}; try --help")),
    }
}

fn one_path(mut rest: impl Iterator<Item = OsString>) -> Result<PathBuf, String> {
    let path = rest.next().ok_or("ARCHIVE path is required")?;
    if let Some(extra) = rest.next() {
        return Err(format!("unexpected argument: {}", extra.to_string_lossy()));
    }
    Ok(PathBuf::from(path))
}

fn export_args(mut rest: impl Iterator<Item = OsString>) -> Result<ExportArgs, String> {
    let mut path = None;
    let mut output = None;
    let mut pages = Pages::all();
    let mut name = DEFAULT_EXPORT_NAME.to_string();
    let mut force = false;

    while let Some(arg) = rest.next() {
        match arg.to_str() {
            Some("--out") => {
                output = Some(PathBuf::from(
                    rest.next().ok_or("--out requires a directory")?,
                ));
            }
            Some("--pages") => {
                let value = rest.next().ok_or("--pages requires a range")?;
                pages = Pages::parse(value.to_str().ok_or("--pages must be UTF-8")?)?;
            }
            Some("--name") => {
                let value = rest.next().ok_or("--name requires a template")?;
                name = value.to_str().ok_or("--name must be UTF-8")?.to_string();
            }
            Some("--force") => force = true,
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument: {}", arg.to_string_lossy())),
        }
    }

    Ok(ExportArgs {
        path: path.ok_or("ARCHIVE path is required")?,
        output: output.ok_or("--out is required")?,
        pages,
        name,
        force,
    })
}

fn render_args(
    mut rest: impl Iterator<Item = OsString>,
) -> Result<(PathBuf, usize, PathBuf), String> {
    let mut path = None;
    let mut page = None;
    let mut output = None;

    while let Some(arg) = rest.next() {
        match arg.to_str() {
            Some("--page") => {
                let value = rest.next().ok_or("--page requires a page number")?;
                page = Some(
                    value
                        .to_str()
                        .and_then(|value| value.parse().ok())
                        .ok_or("--page requires a page number")?,
                );
            }
            Some("--out") => {
                output = Some(PathBuf::from(rest.next().ok_or("--out requires a file")?));
            }
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument: {}", arg.to_string_lossy())),
        }
    }

    Ok((
        path.ok_or("ARCHIVE path is required")?,
        page.ok_or("--page is required")?,
        output.ok_or("--out is required")?,
    ))
}
