#![cfg_attr(windows, windows_subsystem = "windows")]

use mangania::gui;

const USAGE: &str = "\
usage: mangania [--prefetch N] [ARCHIVE]

  --prefetch N   prefetch depth (2 pages per step except single-page mode)
  --help         show this help

Use mangania-cli for list / check / export / render.";

fn main() {
    let args = match gui::args::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("mangania: {error}");
            std::process::exit(2);
        }
    };

    if args.help {
        println!("{USAGE}");
        return;
    }

    if let Err(error) = gui::run(args.path, args.prefetch) {
        eprintln!("mangania: {error}");
        std::process::exit(1);
    }
}
