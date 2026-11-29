//! Command-line parsing and the non-GUI commands.

pub mod check;
pub mod export;
pub mod list;
pub mod render;

mod pages;

use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::DEFAULT_PREFETCH;
use crate::export::DEFAULT_EXPORT_NAME;

pub use pages::Pages;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Gui {
        path: Option<PathBuf>,
    },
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

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub prefetch: Option<usize>,
    pub command: Command,
}

/// Parses the global `--prefetch` option and one subcommand.
///
/// Without a subcommand, the first argument is the GUI archive path.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args, String> {
    let mut args = args;
    let mut prefetch = None;
    let mut rest = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--prefetch") => {
                prefetch = Some(
                    args.next()
                        .and_then(|value| value.to_str().and_then(|value| value.parse().ok()))
                        .unwrap_or(DEFAULT_PREFETCH),
                );
            }
            Some("--help") | Some("-h") => {
                return Ok(Args {
                    prefetch,
                    command: Command::Help,
                });
            }
            _ => rest.push(arg),
        }
    }

    let mut rest = rest.into_iter();
    let Some(first) = rest.next() else {
        return Ok(Args {
            prefetch,
            command: Command::Gui { path: None },
        });
    };
    let command = match first.to_str() {
        Some("list") => Command::List {
            path: one_path(rest)?,
        },
        Some("check") => Command::Check {
            path: one_path(rest)?,
        },
        Some("export") => Command::Export(export_args(rest)?),
        Some("render") => {
            let (path, page, output) = render_args(rest)?;
            Command::Render { path, page, output }
        }
        _ => {
            if let Some(extra) = rest.next() {
                return Err(format!("unexpected argument: {}", extra.to_string_lossy()));
            }
            Command::Gui {
                path: Some(PathBuf::from(first)),
            }
        }
    };
    Ok(Args { prefetch, command })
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
