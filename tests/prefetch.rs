mod common;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use mangania::archive::Archive;
use mangania::render::prefetch::Prefetch;
use mangania::storage::disk_cache::DiskCache;

#[test]
fn prefetches_without_a_winit_event_loop() {
    let image = common::png();
    let path = common::temp_zip(&[
        ("10.png", b"not an image"),
        ("notes.txt", b"ignored"),
        ("2.png", image.as_slice()),
    ]);
    let cache_dir = path.parent().unwrap().join("cache");
    let mut archive = Archive::open(&path).unwrap();
    assert_eq!(archive.pages[0].name, "2.png");
    let pages = std::mem::take(&mut archive.pages).into();
    let mut prefetch =
        Prefetch::start(archive, pages, DiskCache::new(cache_dir.clone()), 2, || {
            true
        });
    prefetch.set_jobs(vec![0]);

    let deadline = Instant::now() + Duration::from_secs(5);
    let (page, result) = loop {
        if let Some(item) = prefetch.poll().into_iter().next() {
            break item;
        }
        assert!(Instant::now() < deadline, "prefetch timed out");
        std::thread::sleep(Duration::from_millis(10));
    };

    assert_eq!(page, 0);
    assert_eq!(result.unwrap().dimensions(), (4, 3));
    assert!(std::fs::read_dir(&cache_dir).unwrap().next().is_some());

    drop(prefetch);
    common::cleanup(&path);
}

#[test]
fn decodes_two_pages_with_two_threads() {
    let image = common::png();
    let path = common::temp_zip(&[("1.png", image.as_slice()), ("2.png", image.as_slice())]);
    let cache_dir = path.parent().unwrap().join("cache");
    let mut archive = Archive::open(&path).unwrap();
    let pages = std::mem::take(&mut archive.pages).into();
    let mut prefetch = Prefetch::start(archive, pages, DiskCache::new(cache_dir), 2, || true);
    prefetch.set_jobs(vec![0, 1]);

    let mut finished = HashSet::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while finished.len() < 2 {
        for (page, result) in prefetch.poll() {
            result.unwrap();
            finished.insert(page);
        }
        assert!(Instant::now() < deadline, "prefetch timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(finished, HashSet::from([0, 1]));

    drop(prefetch);
    common::cleanup(&path);
}

#[test]
fn queued_jobs_keep_the_requested_order() {
    let image = common::png();
    let path = common::temp_zip(&[("1.png", image.as_slice()), ("2.png", image.as_slice())]);
    let cache_dir = path.parent().unwrap().join("cache");
    let mut archive = Archive::open(&path).unwrap();
    let pages = std::mem::take(&mut archive.pages).into();
    let mut prefetch = Prefetch::start(archive, pages, DiskCache::new(cache_dir), 1, || true);
    prefetch.set_jobs(vec![1, 0]);

    // The worker is single-threaded, so the first requested page must finish
    // first. Rebuilding the queue must preserve the order of the list.
    let mut order = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while order.len() < 2 {
        for (page, result) in prefetch.poll() {
            result.unwrap();
            order.push(page);
        }
        assert!(Instant::now() < deadline, "prefetch timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(order, vec![1, 0]);

    drop(prefetch);
    common::cleanup(&path);
}
