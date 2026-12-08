mod common;

use std::path::{Path, PathBuf};

use image::ImageFormat;
use mangania::archive::open::Entry;
use mangania::config::Config;
use mangania::export;
use mangania::storage::disk_cache::DiskCache;

fn save_first(
    cache: &DiskCache,
    archive: &Path,
    out_dir: &Path,
    template: &str,
) -> Result<PathBuf, String> {
    let mut entry = Entry::open(archive)?;
    let page = entry.page(0).cloned().ok_or("page out of range")?;
    let output = export::output_path(&entry, 0, &page, out_dir, template);
    export::save_page(&mut entry, &page, &output, cache)?;
    Ok(output)
}

#[test]
fn expands_placeholders() {
    assert_eq!(
        export::expand_name("{book}_{page:03}_{name}", "book", 7, "001"),
        "book_007_001"
    );
    assert_eq!(export::expand_name("{page:000}", "book", 7, "001"), "007");
    assert_eq!(export::expand_name("{page}", "book", 7, "001"), "7");
    assert_eq!(
        export::expand_name("{unknown}", "book", 7, "001"),
        "{unknown}"
    );
}

#[test]
fn sanitizes_unsafe_names() {
    let name = export::sanitize_filename("a/b:c*?.jpg");
    assert!(!name.contains(['/', ':', '*', '?']));
    assert_eq!(export::sanitize_filename("CON"), "_CON");
    assert_eq!(export::sanitize_filename("..."), "page");
}

#[test]
fn saves_original_entry_bytes() {
    let image = common::png();
    let archive_path = common::temp_zip(&[("001.png", image.as_slice())]);
    let out_dir = archive_path.parent().unwrap().join("out");
    let cache = common::cache_for(&archive_path);
    let output = save_first(&cache, &archive_path, &out_dir, "{book}_{page:03}_{name}").unwrap();

    assert_eq!(output, out_dir.join("book_001_001.png"));
    assert_eq!(std::fs::read(&output).unwrap(), image);
    common::cleanup(&archive_path);
}

#[test]
fn saves_original_bmp_bytes_and_extension() {
    let image = common::encoded(ImageFormat::Bmp);
    let archive_path = common::temp_zip(&[("001.bmp", image.as_slice())]);
    let out_dir = archive_path.parent().unwrap().join("out");
    let cache = common::cache_for(&archive_path);
    let output = save_first(&cache, &archive_path, &out_dir, "{book}_{page:03}_{name}").unwrap();

    assert_eq!(output, out_dir.join("book_001_001.bmp"));
    assert_eq!(std::fs::read(&output).unwrap(), image);
    common::cleanup(&archive_path);
}

#[test]
fn saves_a_page_from_an_image_directory() {
    let image = common::png();
    let root = common::temp_dir();
    let archive_path = root.join("book.v2");
    std::fs::create_dir(&archive_path).unwrap();
    std::fs::write(archive_path.join("001.png"), &image).unwrap();
    let out_dir = root.join("out");
    let cache = DiskCache::new(root.join("cache"));
    let output = save_first(&cache, &archive_path, &out_dir, "{book}_{page:03}_{name}").unwrap();

    assert_eq!(output, out_dir.join("book.v2_001_001.png"));
    assert_eq!(std::fs::read(&output).unwrap(), image);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rejects_export_to_the_original_image_or_a_hard_link() {
    let root = common::temp_dir();
    let image = common::png();
    let source = root.join("001.png");
    std::fs::write(&source, &image).unwrap();
    let out_dir = root.join("out");
    std::fs::create_dir(&out_dir).unwrap();
    let alias = out_dir.join("001.png");
    std::fs::hard_link(&source, &alias).unwrap();
    let cache = DiskCache::new(root.join("cache"));

    for directory in [&root, &out_dir] {
        let error = save_first(&cache, &root, directory, "{name}").unwrap_err();
        assert!(error.contains("the same file"), "{error}");
        assert_eq!(std::fs::read(&source).unwrap(), image);
        assert_eq!(std::fs::read(&alias).unwrap(), image);
    }

    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn saves_several_pages_from_one_open_archive() {
    let path = common::temp_zip(&[("2.png", b"two"), ("10.png", b"ten")]);
    let out = path.parent().unwrap().join("out");
    let cache = common::cache_for(&path);
    let mut entry = Entry::open(&path).unwrap();
    let pages: Vec<_> = entry.pages().to_vec();

    let first = export::output_path(&entry, 0, &pages[0], &out, "{page:03}");
    let second = export::output_path(&entry, 1, &pages[1], &out, "{page:03}");
    export::save_page(&mut entry, &pages[0], &first, &cache).unwrap();
    export::save_page(&mut entry, &pages[1], &second, &cache).unwrap();

    assert_eq!(first, out.join("001.png"));
    assert_eq!(second, out.join("002.png"));
    assert_eq!(std::fs::read(first).unwrap(), b"two");
    assert_eq!(std::fs::read(second).unwrap(), b"ten");
    common::cleanup(&path);
}

#[test]
fn saves_sorted_page_with_matching_name_and_bytes() {
    let archive_path = common::temp_zip(&[
        ("10.jpg", b"ten"),
        ("notes.txt", b"ignored"),
        ("2.png", b"two"),
    ]);
    let out_dir = archive_path.parent().unwrap().join("out");
    let cache = common::cache_for(&archive_path);
    std::fs::create_dir(&out_dir).unwrap();
    std::fs::write(out_dir.join("1_2.png"), b"old output").unwrap();
    let output = save_first(&cache, &archive_path, &out_dir, "{page}_{name}").unwrap();
    assert_eq!(output, out_dir.join("1_2.png"));
    assert_eq!(std::fs::read(output).unwrap(), b"two");
    common::cleanup(&archive_path);
}

#[test]
fn saves_viewed_image_after_directory_order_changes() {
    let root = common::temp_dir();
    let source = root.join("book");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("2.png"), b"selected").unwrap();
    let entry = Entry::open(&source).unwrap();
    let page = entry.page(0).unwrap();
    let config = Config {
        export_dir: Some(root.join("out")),
        export_name: "{page}_{name}".into(),
        ..Config::default()
    };
    let cache = DiskCache::new(root.join("cache"));

    std::fs::write(source.join("1.png"), b"other").unwrap();
    let output = export::save_viewed_page(&source, 0, page, &config, &cache).unwrap();
    assert!(output.ends_with("1_2.png"));
    assert_eq!(std::fs::read(&output).unwrap(), b"selected");

    std::fs::remove_file(source.join("2.png")).unwrap();
    assert!(export::save_viewed_page(&source, 0, page, &config, &cache).is_err());
    assert_eq!(std::fs::read(output).unwrap(), b"selected");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_zip_page_when_entry_number_and_name_do_not_match() {
    let path = common::temp_zip(&[("1.png", b"one"), ("2.png", b"two")]);
    let entry = Entry::open(&path).unwrap();
    let mut selected = entry.page(0).unwrap().clone();
    selected.entry = entry.page(1).unwrap().entry;
    let out = path.parent().unwrap().join("out");
    let config = Config {
        export_dir: Some(out.clone()),
        ..Config::default()
    };

    assert!(
        export::save_viewed_page(&path, 0, &selected, &config, &common::cache_for(&path)).is_err()
    );
    assert!(!out.exists());
    common::cleanup(&path);
}
