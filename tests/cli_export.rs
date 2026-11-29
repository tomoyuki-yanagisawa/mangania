mod common;

use std::path::Path;

use mangania::cli::Pages;
use mangania::cli::export::export;
use mangania::storage::disk_cache::DiskCache;

fn run(path: &Path, out: &Path, pages: Pages, name: &str, force: bool) -> Result<(), String> {
    let cache: DiskCache = common::cache_for(path);
    export(path, out, pages, name, force, &cache).map_err(|error| error.to_string())
}

#[test]
fn exports_every_page_with_the_gui_default_name() {
    let path = common::temp_zip(&[("2.png", b"two"), ("10.png", b"ten")]);
    let out = path.parent().unwrap().join("out");

    run(&path, &out, Pages::all(), "{book}_{page:03}", false).unwrap();

    assert_eq!(std::fs::read(out.join("book_001.png")).unwrap(), b"two");
    assert_eq!(std::fs::read(out.join("book_002.png")).unwrap(), b"ten");
    common::cleanup(&path);
}

#[test]
fn exports_only_the_requested_range() {
    let path = common::temp_zip(&[("1.png", b"one"), ("2.png", b"two"), ("3.png", b"three")]);
    let out = path.parent().unwrap().join("out");

    run(
        &path,
        &out,
        Pages::parse("2-2").unwrap(),
        "{page:03}",
        false,
    )
    .unwrap();

    assert!(!out.join("001.png").exists());
    assert_eq!(std::fs::read(out.join("002.png")).unwrap(), b"two");
    assert!(!out.join("003.png").exists());
    common::cleanup(&path);
}

#[test]
fn keeps_existing_files_without_force_and_replaces_them_with_it() {
    let path = common::temp_zip(&[("1.png", b"new")]);
    let out = path.parent().unwrap().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("book_001.png"), b"old").unwrap();

    run(&path, &out, Pages::all(), "{book}_{page:03}", false).unwrap();
    assert_eq!(std::fs::read(out.join("book_001.png")).unwrap(), b"old");

    run(&path, &out, Pages::all(), "{book}_{page:03}", true).unwrap();
    assert_eq!(std::fs::read(out.join("book_001.png")).unwrap(), b"new");
    common::cleanup(&path);
}

#[test]
fn rejects_a_template_that_repeats_a_name_before_writing() {
    let path = common::temp_zip(&[("1.png", b"one"), ("2.png", b"two")]);
    let out = path.parent().unwrap().join("out");

    let error = run(&path, &out, Pages::all(), "{book}", false).unwrap_err();

    assert!(error.contains("repeats"), "unexpected error: {error}");
    assert!(!out.exists());
    common::cleanup(&path);
}

#[test]
fn rejects_a_range_without_matches() {
    let path = common::temp_zip(&[("1.png", b"one")]);
    let out = path.parent().unwrap().join("out");

    let error = run(&path, &out, Pages::parse("5-6").unwrap(), "{page}", false).unwrap_err();

    assert!(
        error.contains("no pages matched"),
        "unexpected error: {error}"
    );
    common::cleanup(&path);
}

#[test]
fn exports_an_image_directory_page() {
    let root = common::temp_dir();
    let source = root.join("book.v2");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("1.png"), b"image").unwrap();
    let out = root.join("out");

    run(&source, &out, Pages::all(), "{book}_{page:03}", false).unwrap();

    assert_eq!(
        std::fs::read(out.join("book.v2_001.png")).unwrap(),
        b"image"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_to_overwrite_the_source_image() {
    let root = common::temp_dir();
    std::fs::write(root.join("1.png"), b"image").unwrap();

    let error = run(&root, &root, Pages::all(), "{name}", true).unwrap_err();

    assert!(error.contains("the same file"), "unexpected error: {error}");
    assert_eq!(std::fs::read(root.join("1.png")).unwrap(), b"image");
    std::fs::remove_dir_all(root).unwrap();
}
