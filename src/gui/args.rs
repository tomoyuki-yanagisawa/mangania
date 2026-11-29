use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::DEFAULT_PREFETCH;

/// Arguments for the GUI executable.
#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub path: Option<PathBuf>,
    pub prefetch: Option<usize>,
    pub help: bool,
}

pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args, String> {
    let mut args = args;
    let mut path = None;
    let mut prefetch = None;
    let mut help = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--prefetch") => {
                prefetch = Some(
                    args.next()
                        .and_then(|value| value.to_str().and_then(|value| value.parse().ok()))
                        .unwrap_or(DEFAULT_PREFETCH),
                );
            }
            Some("--help") | Some("-h") => help = true,
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument: {}", arg.to_string_lossy())),
        }
    }

    Ok(Args {
        path,
        prefetch,
        help,
    })
}

#[cfg(test)]
mod tests {
    use super::parse;
    use std::ffi::OsString;

    fn parse_args(values: &[&str]) -> Result<super::Args, String> {
        parse(values.iter().map(|value| OsString::from(*value)))
    }

    #[test]
    fn parses_a_path_and_prefetch() {
        let args = parse_args(&["--prefetch", "4", "book.zip"]).unwrap();
        assert_eq!(args.prefetch, Some(4));
        assert_eq!(args.path, Some("book.zip".into()));
        assert!(!args.help);
    }

    #[test]
    fn opens_without_arguments() {
        let args = parse_args(&[]).unwrap();
        assert_eq!(args.path, None);
        assert_eq!(args.prefetch, None);
    }

    #[test]
    fn rejects_a_second_path() {
        assert!(parse_args(&["a.zip", "b.zip"]).is_err());
    }
}
