// CLAUDE 28-12-26 :: handy, a few small tools for everyday PC annoyances.
// Standard library only. Everything is read-only except `tidy --go` and `undo`.
mod dupes;
mod port;
mod space;
mod tidy;
mod ui;
mod walk;

use std::path::PathBuf;

const HELP: &str = "handy space [folder]         biggest folders and files
handy dupes [folder]         identical files (changes nothing)
handy tidy  [folder]         preview sorting loose files by type
handy tidy  [folder] --go    do it
handy undo                   reverse the last tidy
handy port  <number>         who is using a port
handy ui    [folder]         all of this as a page in your browser

With no folder, your Downloads folder is used.";

fn downloads() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    PathBuf::from(home).join("Downloads")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let go = args.iter().any(|a| a == "--go");
    let rest: Vec<&String> = args.iter().skip(1).filter(|a| *a != "--go").collect();
    let folder = rest.first().map(PathBuf::from).unwrap_or_else(downloads);
    let command = args.first().map(String::as_str);

    if matches!(command, Some("space" | "dupes" | "tidy" | "ui")) && !folder.is_dir() {
        eprintln!("handy: {} is not a folder", folder.display());
        std::process::exit(1);
    }
    let result = match command {
        Some("space") => space::run(&folder),
        Some("dupes") => dupes::run(&folder),
        Some("tidy") => tidy::run(&folder, go),
        Some("undo") => tidy::undo(),
        Some("ui") => ui::run(folder),
        Some("port") => port::run(rest.first().and_then(|p| p.parse().ok())),
        _ => {
            println!("{HELP}");
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("handy: {e}");
        std::process::exit(1);
    }
}
