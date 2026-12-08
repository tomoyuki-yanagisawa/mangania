use std::ffi::OsString;
use std::path::PathBuf;

/// Arguments for the GUI executable.
#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub path: Option<PathBuf>,
    pub help: bool,
}

pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args, String> {
    let mut path = None;
    let mut help = false;

    for arg in args {
        match arg.to_str() {
            Some("--help") | Some("-h") => help = true,
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument: {}", arg.to_string_lossy())),
        }
    }

    Ok(Args { path, help })
}

#[cfg(test)]
mod tests {
    use super::parse;
    use std::ffi::OsString;

    fn parse_args(values: &[&str]) -> Result<super::Args, String> {
        parse(values.iter().map(|value| OsString::from(*value)))
    }

    #[test]
    fn parses_a_path() {
        let args = parse_args(&["book.zip"]).unwrap();
        assert_eq!(args.path, Some("book.zip".into()));
        assert!(!args.help);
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
}
