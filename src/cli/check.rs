use std::error::Error;
use std::io;
use std::path::Path;

use crate::archive::open::Entry;
use crate::render::decode::decode_page;
use crate::storage::disk_cache::DiskCache;

pub fn check(path: &Path, cache: &DiskCache) -> Result<(), Box<dyn Error>> {
    let mut entry = Entry::open(path).map_err(io::Error::other)?;
    let total = entry.page_count();
    let mut failed = 0;

    for page in 0..total {
        let Some(page_info) = entry.page(page).cloned() else {
            continue;
        };
        let result = cache
            .page_path(&mut entry.archive, &page_info)
            .and_then(|file| decode_page(cache, &file));
        if let Err(error) = result {
            failed += 1;
            eprintln!("page {} ({}): {error}", page + 1, page_info.name);
        }
    }

    println!("checked {total} page(s), {failed} failed");
    if failed > 0 {
        return Err(io::Error::other(format!("{failed} page(s) failed")).into());
    }
    Ok(())
}
