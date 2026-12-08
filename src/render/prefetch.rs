use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Instant;

use image::RgbaImage;

use crate::archive::Archive;
use crate::debug_log;
use crate::render::decode::decode_page;
use crate::storage::disk_cache::DiskCache;

struct Queue {
    jobs: VecDeque<usize>,
    closed: bool,
}

impl Queue {
    fn take_batch(&mut self, batch_size: usize) -> Vec<usize> {
        self.jobs.drain(..self.jobs.len().min(batch_size)).collect()
    }
}

struct Shared {
    queue: Mutex<Queue>,
    ready: Condvar,
}

pub struct Prefetch {
    shared: Arc<Shared>,
    results: Receiver<(usize, Result<Arc<RgbaImage>, String>)>,
    in_flight: HashSet<usize>,
}

impl Prefetch {
    /// Spawns one queue worker. Up to `batch_size` pages are extracted
    /// sequentially, then decoded in parallel with scoped threads.
    ///
    /// The worker uses the display-ordered page list from `archive`.
    pub fn start(
        mut archive: Archive,
        cache: DiskCache,
        batch_size: usize,
        notify: impl Fn() -> bool + Send + 'static,
    ) -> Self {
        let batch_size = batch_size.max(1);
        let pages = Arc::clone(&archive.pages);
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue {
                jobs: VecDeque::new(),
                closed: false,
            }),
            ready: Condvar::new(),
        });
        let (sender, results) = mpsc::sync_channel(batch_size);
        let worker_shared = Arc::clone(&shared);
        thread::spawn(move || {
            debug_log::log(format_args!("worker: started batch_size={batch_size}"));
            loop {
                let jobs = {
                    let mut queue = worker_shared.queue.lock().unwrap();
                    loop {
                        if queue.closed {
                            debug_log::log(format_args!("worker: closed"));
                            return;
                        }
                        if !queue.jobs.is_empty() {
                            break queue.take_batch(batch_size);
                        }
                        queue = worker_shared.ready.wait(queue).unwrap();
                    }
                };

                let mut extracted = Vec::with_capacity(jobs.len());
                for page in jobs {
                    let started = Instant::now();
                    let file = pages
                        .get(page)
                        .ok_or_else(|| "page out of range".to_string())
                        .and_then(|source| {
                            debug_log::log(format_args!(
                                "job start: page={} entry={} batch={}",
                                page + 1,
                                source.entry,
                                extracted.len() + 1
                            ));
                            cache.page_path(&mut archive, source)
                        });
                    extracted.push((page, file, started));
                }

                let mut keep_going = true;
                thread::scope(|scope| {
                    let mut handles = Vec::with_capacity(extracted.len());
                    for (page, file, started) in extracted {
                        let cache = &cache;
                        handles.push((
                            page,
                            started,
                            scope.spawn(move || match file {
                                Ok(file) => {
                                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            let image = decode_page(cache, &file)?;
                                            debug_log::log(format_args!(
                                                "job decode: page={} {}x{} in {:.1}ms",
                                                page + 1,
                                                image.width(),
                                                image.height(),
                                                started.elapsed().as_secs_f64() * 1000.0
                                            ));
                                            Ok(Arc::new(image))
                                        },
                                    )) {
                                        Ok(result) => result,
                                        Err(payload) => Err(format!(
                                            "decode panicked: {}",
                                            panic_message(payload)
                                        )),
                                    }
                                }
                                Err(error) => Err(error),
                            }),
                        ));
                    }

                    for (page, started, handle) in handles {
                        let page_number = page.saturating_add(1);
                        let result = match handle.join() {
                            Ok(result) => result,
                            Err(payload) => {
                                Err(format!("decode panicked: {}", panic_message(payload)))
                            }
                        };
                        if let Err(error) = &result {
                            debug_log::log(format_args!("job failed: page={page_number} {error}"));
                        }
                        if sender.send((page, result)).is_err() {
                            debug_log::log(format_args!("worker: result receiver dropped"));
                            keep_going = false;
                            break;
                        }
                        debug_log::log(format_args!(
                            "job done: page={page_number} in {:.1}ms",
                            started.elapsed().as_secs_f64() * 1000.0
                        ));
                        if !notify() {
                            debug_log::log(format_args!("worker: notify failed"));
                            keep_going = false;
                            break;
                        }
                    }
                });

                if !keep_going {
                    return;
                }
            }
        });

        Self {
            shared,
            results,
            in_flight: HashSet::new(),
        }
    }

    /// Replaces the queued jobs with indices into the shared page list. The caller
    /// puts uncached visible pages first, followed by prefetch pages. Jobs already
    /// taken by the worker are kept and their results still arrive.
    pub fn set_jobs(&mut self, jobs: Vec<usize>) {
        let mut queue = self.shared.queue.lock().unwrap();
        if queue.closed {
            return;
        }
        // Queued jobs are only page metadata. Rebuilding them is cheap and
        // drops pages that are no longer near the current position.
        for page in queue.jobs.drain(..) {
            self.in_flight.remove(&page);
        }
        for page in jobs {
            if self.in_flight.insert(page) {
                debug_log::log(format_args!("request: page={}", page.saturating_add(1)));
                queue.jobs.push_back(page);
            }
        }
        drop(queue);
        self.shared.ready.notify_one();
    }

    pub fn poll(&mut self) -> Vec<(usize, Result<Arc<RgbaImage>, String>)> {
        let mut finished = Vec::new();
        while let Ok((page, result)) = self.results.try_recv() {
            self.in_flight.remove(&page);
            finished.push((page, result));
        }
        finished
    }

    /// Drops queued jobs that have not started yet. Running jobs cannot be cancelled.
    pub fn clear_pending(&mut self) {
        let mut queue = self.shared.queue.lock().unwrap();
        for page in queue.jobs.drain(..) {
            self.in_flight.remove(&page);
        }
    }
}

impl Drop for Prefetch {
    fn drop(&mut self) {
        debug_log::log(format_args!("worker: stopping"));
        self.shared.queue.lock().unwrap().closed = true;
        self.shared.ready.notify_all();
    }
}

#[cfg(test)]
impl Prefetch {
    /// A prefetch that accepts jobs but never runs them, for tests that do not
    /// exercise decoding.
    pub(crate) fn idle() -> Self {
        let (_sender, results) = mpsc::sync_channel(0);
        Self {
            shared: Arc::new(Shared {
                queue: Mutex::new(Queue {
                    jobs: VecDeque::new(),
                    closed: false,
                }),
                ready: Condvar::new(),
            }),
            results,
            in_flight: HashSet::new(),
        }
    }

    /// Pages currently queued, in worker order. For tests that inspect ordering.
    pub(crate) fn queued_pages(&self) -> Vec<usize> {
        self.shared
            .queue
            .lock()
            .unwrap()
            .jobs
            .iter()
            .copied()
            .collect()
    }
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::Prefetch;

    #[test]
    fn replacing_pending_jobs_keeps_the_taken_batch_in_flight() {
        let mut prefetch = Prefetch::idle();
        prefetch.set_jobs(vec![3, 2, 1]);

        let batch = prefetch.shared.queue.lock().unwrap().take_batch(2);
        assert_eq!(batch, [3, 2]);

        prefetch.set_jobs(vec![3, 4, 2, 4, 5]);
        assert_eq!(prefetch.queued_pages(), [4, 5]);
        assert!(!prefetch.in_flight.contains(&1));
    }
}
