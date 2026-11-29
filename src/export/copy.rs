use std::io;
use std::path::Path;

use same_file::Handle;

use crate::storage::atomic_write::atomic_write;

/// Copies `source` to `output`, refusing to overwrite the source itself.
pub(super) fn copy_page(source: &Path, output: &Path) -> io::Result<()> {
    let mut source = Handle::from_path(source)?;
    match Handle::from_path(output) {
        Ok(existing) if existing == source => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "source and destination are the same file",
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    atomic_write(output, |file| {
        io::copy(source.as_file_mut(), file)?;
        Ok(())
    })
}
