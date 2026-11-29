mod common;

use mangania::cli;

#[test]
fn checks_a_valid_archive() {
    let image = common::png();
    let path = common::temp_zip(&[("1.png", image.as_slice())]);

    cli::check::check(&path, &common::cache_for(&path)).unwrap();

    common::cleanup(&path);
}

#[test]
fn check_fails_on_a_bad_image() {
    let path = common::temp_zip(&[("1.png", b"not an image".as_slice())]);

    assert!(cli::check::check(&path, &common::cache_for(&path)).is_err());

    common::cleanup(&path);
}

#[test]
fn lists_a_valid_archive() {
    let path = common::temp_zip(&[("1.png", common::png().as_slice())]);

    cli::list::list(&path).unwrap();

    common::cleanup(&path);
}

#[test]
fn renders_a_page_to_a_file() {
    let image = common::png();
    let path = common::temp_zip(&[("1.png", image.as_slice())]);
    let output = path.parent().unwrap().join("out.png");

    cli::render::render(&path, 1, &output, &common::cache_for(&path)).unwrap();

    assert!(output.exists());
    common::cleanup(&path);
}
