use std::collections::HashSet;
use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use crate::archive::{Page, open::Entry};
use crate::export;
use crate::storage::disk_cache::DiskCache;

use super::Pages;

struct Job {
    index: usize,
    page: Page,
    output: PathBuf,
}

/// Writes the selected pages as ordinary image files with their original bytes.
pub fn export(
    path: &Path,
    output_dir: &Path,
    pages: Pages,
    template: &str,
    force: bool,
    cache: &DiskCache,
) -> Result<(), Box<dyn Error>> {
    let mut entry = Entry::open(path).map_err(io::Error::other)?;
    let total = entry.page_count();
    let jobs = plan(&entry, total, output_dir, pages, template)?;
    if jobs.is_empty() {
        return Err(io::Error::other(format!("no pages matched {pages} of {total}")).into());
    }

    let mut written = 0;
    let mut skipped = 0;
    let mut failed = 0;
    let mut first_error = None;
    for job in jobs {
        if !force && job.output.exists() {
            skipped += 1;
            println!("skip {} (exists)", job.output.display());
            continue;
        }
        match export::save_page(
            &mut entry, job.index, &job.page, output_dir, template, cache,
        ) {
            Ok(path) => {
                written += 1;
                println!("wrote {}", path.display());
            }
            Err(error) => {
                failed += 1;
                eprintln!("page {} ({}): {error}", job.index + 1, job.page.name);
                first_error.get_or_insert(error);
            }
        }
    }

    println!("exported {written} page(s), skipped {skipped}, failed {failed}");
    if failed > 0 {
        let detail = first_error.unwrap_or_default();
        return Err(io::Error::other(format!("{failed} page(s) failed: {detail}")).into());
    }
    Ok(())
}

/// Collects the pages to write, rejecting output names that would overwrite
/// each other. Nothing is written if a name repeats.
fn plan(
    entry: &Entry,
    total: usize,
    output_dir: &Path,
    pages: Pages,
    template: &str,
) -> Result<Vec<Job>, Box<dyn Error>> {
    let mut jobs = Vec::new();
    let mut seen = HashSet::new();
    for index in 0..total {
        if !pages.contains(index + 1) {
            continue;
        }
        let page = entry
            .page(index)
            .cloned()
            .ok_or_else(|| io::Error::other("page out of range"))?;
        let output = export::output_path(entry, index, &page, output_dir, template);
        if !seen.insert(output.clone()) {
            return Err(io::Error::other(format!(
                "output name repeats: {} (check --name)",
                output.display()
            ))
            .into());
        }
        jobs.push(Job {
            index,
            page,
            output,
        });
    }
    Ok(jobs)
}
