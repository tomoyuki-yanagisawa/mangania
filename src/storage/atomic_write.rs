use std::fs::{self, File};
use std::io;
use std::path::Path;

use tempfile::{Builder, NamedTempFile};

/// Creates a temporary file in `parent` without replacing an existing one.
///
/// `prefix` keeps different callers' temporary files distinguishable.
pub(crate) fn create_temp(parent: &Path, prefix: &str) -> io::Result<NamedTempFile> {
    Builder::new().prefix(prefix).tempfile_in(parent)
}

/// Replaces `path` only after writing and syncing a file in the same directory.
pub(crate) fn atomic_write(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temp = create_temp(parent, ".mangania-")?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist(path).map(|_| ()).map_err(|error| error.error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn failed_write_preserves_existing_file() {
        let dir =
            std::env::temp_dir().join(format!("mangania-atomic-write-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let output = dir.join("page.png");
        fs::write(&output, b"previous image").unwrap();

        assert!(
            atomic_write(&output, |file| {
                file.write_all(b"partial image")?;
                Err(io::Error::other("copy interrupted"))
            })
            .is_err()
        );
        assert_eq!(fs::read(&output).unwrap(), b"previous image");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);

        fs::remove_file(output).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
