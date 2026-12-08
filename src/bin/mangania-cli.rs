use std::error::Error;

use clap::Parser;
use mangania::cli::{self, Cli, Command};
use mangania::storage::disk_cache::DiskCache;

fn main() {
    let cli = Cli::parse();

    if let Err(error) = run(cli.command) {
        eprintln!("mangania-cli: {error}");
        std::process::exit(1);
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::List { archive } => cli::list::list(&archive),
        Command::Check { archive } => cli::check::check(&archive, &DiskCache::default()),
        Command::Export(args) => cli::export::export(
            &args.archive,
            &args.out,
            args.pages(),
            &args.name,
            args.force,
            &DiskCache::default(),
        ),
    }
}
