use std::error::Error;

use mangania::cli::{self, Command};
use mangania::storage::disk_cache::DiskCache;

const USAGE: &str = "\
usage:
  mangania-cli list ARCHIVE
  mangania-cli check ARCHIVE
  mangania-cli export ARCHIVE --out DIR [--pages RANGE] [--name TEMPLATE] [--force]
  mangania-cli render ARCHIVE --page N --out FILE
  mangania-cli --help

  --pages        pages to export: N, N-M, or N- (1-based, default all)
  --name         output name template (default {book}_{page:03})
  --force        overwrite existing files
  --help         show this help";

fn main() {
    let command = match cli::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("mangania-cli: {error}");
            std::process::exit(2);
        }
    };

    if let Err(error) = run(command) {
        eprintln!("mangania-cli: {error}");
        std::process::exit(1);
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Help => {
            println!("{USAGE}");
            Ok(())
        }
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
