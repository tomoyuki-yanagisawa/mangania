//! Saving pages as ordinary image files.
//!
//! The GUI saves one displayed page; the CLI writes pages in bulk. Both use
//! [`save_page`], which copies the original bytes from the disk cache.

mod copy;
mod name;

use std::path::{Path, PathBuf};

use crate::archive::{Page, open::Entry};
use crate::config::Config;
use crate::storage::disk_cache::DiskCache;

pub use name::{DEFAULT_EXPORT_NAME, expand_name, sanitize_filename};

pub fn save_current_page(
    archive_path: &Path,
    index: usize,
    config: &Config,
    cache: &DiskCache,
) -> Result<PathBuf, String> {
    let mut entry = Entry::open(archive_path)?;
    let page = entry
        .page(index)
        .cloned()
        .ok_or_else(|| "page out of range".to_string())?;
    save_page(
        &mut entry,
        index,
        &page,
        &config.resolved_export_dir(),
        template(config),
        cache,
    )
}

/// Saves a page from an earlier index. `index` is its original display index,
/// used only to expand the export filename.
pub fn save_viewed_page(
    archive_path: &Path,
    index: usize,
    selected: &Page,
    config: &Config,
    cache: &DiskCache,
) -> Result<PathBuf, String> {
    let mut entry = Entry::open(archive_path)?;
    let is_directory = entry.archive.directory_root().is_some();
    let page = entry
        .pages()
        .iter()
        .find(|candidate| {
            candidate.name == selected.name && (is_directory || candidate.entry == selected.entry)
        })
        .cloned()
        .ok_or_else(|| format!("selected page is no longer available: {}", selected.name))?;
    save_page(
        &mut entry,
        index,
        &page,
        &config.resolved_export_dir(),
        template(config),
        cache,
    )
}

/// The output path for one page, before anything is written.
pub fn output_path(
    entry: &Entry,
    index: usize,
    page: &Page,
    output_dir: &Path,
    template: &str,
) -> PathBuf {
    let book = name::book_name(&entry.path, entry.archive.directory_root().is_some());
    let stem = name::page_file_stem(template, &book, index + 1, &page.name);
    output_dir.join(format!("{stem}.{}", name::extension(&page.name)))
}

/// Writes one page of an already-open archive into `output_dir`.
///
/// `index` is the zero-based display index, used for `{page}`. The file keeps
/// the entry's extension and contains the original bytes.
pub fn save_page(
    entry: &mut Entry,
    index: usize,
    page: &Page,
    output_dir: &Path,
    template: &str,
    cache: &DiskCache,
) -> Result<PathBuf, String> {
    let output = output_path(entry, index, page, output_dir, template);
    let source = cache.page_path(&mut entry.archive, page)?.path;
    copy::copy_page(&source, &output)
        .map_err(|error| format!("copy {} to {}: {error}", source.display(), output.display()))?;
    Ok(output)
}

fn template(config: &Config) -> &str {
    if config.export_name.trim().is_empty() {
        DEFAULT_EXPORT_NAME
    } else {
        &config.export_name
    }
}
