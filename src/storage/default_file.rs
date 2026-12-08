use std::io::{self, Write};
use std::path::Path;

/// Creates `path` with `contents` unless it already exists.
///
/// Parent directories are created as needed. An existing file is never
/// replaced, so user edits survive a restart.
pub(crate) fn create_if_missing(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => file.write_all(contents),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::create_if_missing;

    #[test]
    fn creates_missing_parents_and_keeps_existing_contents() {
        let dir =
            std::env::temp_dir().join(format!("mangania-default-file-{}", std::process::id()));
        let path = dir.join("nested").join("config.toml");

        create_if_missing(&path, b"first").unwrap();
        create_if_missing(&path, b"second").unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
