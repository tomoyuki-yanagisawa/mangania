use std::error::Error;
use std::io;
use std::path::Path;

use crate::archive::open::Entry;

pub fn list(path: &Path) -> Result<(), Box<dyn Error>> {
    let entry = Entry::open(path).map_err(io::Error::other)?;
    for (index, page) in entry.pages().iter().enumerate() {
        println!("{}\t{}", index + 1, page.name);
    }
    println!("{} page(s)", entry.page_count());
    Ok(())
}
