mod common;

use mangania::cli;

#[test]
fn checks_a_valid_archive() {
    let image = common::png();
    let (_dir, path) = common::temp_zip(&[("1.png", image.as_slice())]);

    cli::check::check(&path, &common::cache_for(&path)).unwrap();
}

#[test]
fn check_fails_on_a_bad_image() {
    let (_dir, path) = common::temp_zip(&[("1.png", b"not an image".as_slice())]);

    assert!(cli::check::check(&path, &common::cache_for(&path)).is_err());
}

#[test]
fn lists_a_valid_archive() {
    let (_dir, path) = common::temp_zip(&[("1.png", common::png().as_slice())]);

    cli::list::list(&path).unwrap();
}
