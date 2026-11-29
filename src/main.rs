#![cfg_attr(windows, windows_subsystem = "windows")]

use std::error::Error;

use mangania::app;
use mangania::cli::{self, Args, Command};
use mangania::storage::disk_cache::DiskCache;

const USAGE: &str = "\
usage:
  mangania [--prefetch N] [ARCHIVE]
  mangania list ARCHIVE
  mangania check ARCHIVE
  mangania export ARCHIVE --out DIR [--pages RANGE] [--name TEMPLATE] [--force]
  mangania render ARCHIVE --page N --out FILE
  mangania --help

  --prefetch N   prefetch depth (2 pages per step except single-page mode)
  --pages        pages to export: N, N-M, or N- (1-based, default all)
  --name         output name template (default {book}_{page:03})
  --force        overwrite existing files
  --help         show this help";

fn main() {
    #[cfg(windows)]
    if std::env::args_os().len() > 1 {
        mangania::attach_parent_console();
    }

    let args = match cli::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("mangania: {error}");
            std::process::exit(2);
        }
    };

    if let Err(error) = run(args) {
        eprintln!("mangania: {error}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<(), Box<dyn Error>> {
    let prefetch = args.prefetch;
    match args.command {
        Command::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Command::Gui { path } => app::run(path, prefetch),
        Command::List { path } => cli::list::list(&path),
        Command::Check { path } => cli::check::check(&path, &DiskCache::default()),
        Command::Export(args) => cli::export::export(
            &args.path,
            &args.output,
            args.pages,
            &args.name,
            args.force,
            &DiskCache::default(),
        ),
        Command::Render { path, page, output } => {
            cli::render::render(&path, page, &output, &DiskCache::default())
        }
    }
}
