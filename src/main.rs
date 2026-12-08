#![cfg_attr(windows, windows_subsystem = "windows")]

use clap::Parser;

use mangania::gui;
use mangania::gui::args::Args;

fn main() {
    let args = Args::parse();

    if let Err(error) = gui::run(args.path) {
        eprintln!("mangania: {error}");
        std::process::exit(1);
    }
}
