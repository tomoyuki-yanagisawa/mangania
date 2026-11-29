use std::error::Error;
use std::io;
use std::path::Path;

use crate::archive::open::Entry;
use crate::render::decode::decode_page;
use crate::storage::disk_cache::DiskCache;

/// Decodes one page at its original size and writes it as an image file.
pub fn render(
    path: &Path,
    page: usize,
    output: &Path,
    cache: &DiskCache,
) -> Result<(), Box<dyn Error>> {
    let mut entry = Entry::open(path).map_err(io::Error::other)?;
    let index = page
        .checked_sub(1)
        .ok_or_else(|| io::Error::other("page must be >= 1"))?;
    let page_info = entry
        .page(index)
        .cloned()
        .ok_or_else(|| io::Error::other("page out of range"))?;
    let file = cache
        .page_path(&mut entry.archive, &page_info)
        .map_err(io::Error::other)?;
    let image = decode_page(cache, &file).map_err(io::Error::other)?;
    image::DynamicImage::ImageRgba8(image).save(output)?;
    println!("wrote {}", output.display());
    Ok(())
}
