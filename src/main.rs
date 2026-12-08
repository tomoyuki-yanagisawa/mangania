#![cfg_attr(windows, windows_subsystem = "windows")]

use mangania::gui;

const USAGE: &str = "\
usage: mangania [ARCHIVE]

  --help         show this help

Use mangania-cli for list / check / export.";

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

    if let Err(error) = gui::run(args.path) {
        eprintln!("mangania: {error}");
        std::process::exit(1);
    }
}
