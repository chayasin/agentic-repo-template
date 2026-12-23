mod dates;
pub mod links;
mod moving;
mod split;

use std::path::Path;

fn regrouped() -> i32 {
    eprintln!("regroup already ran: the repo is in the new layout; nothing was changed");
    2
}

fn finished(result: Result<(), String>) -> i32 {
    result.map_or_else(
        |message| {
            eprintln!("{message}");
            2
        },
        |()| 0,
    )
}

pub fn run(command: &str, args: &[String]) -> i32 {
    let root = Path::new(".");
    let first = args.first().map_or("", String::as_str);
    let second = args.get(1).map_or("", String::as_str);
    let result = match command {
        "move" if !second.is_empty() => moving::move_path(root, first, second),
        "split" if !first.is_empty() => split::split_doc(root, first),
        "regroup" => return regrouped(),
        "move-to-dates" => return finished(dates::run(root, args)),
        _ => {
            println!(
                "usage: move <from> <to> | split <doc> | regroup | move-to-dates [--dry-run] [--map <file>]"
            );
            return 1;
        }
    };
    match result {
        Ok(changed) => {
            for path in changed {
                println!("changed {path}");
            }
            println!(
                "next: add the new paths to their folder's README.md, then just check structure"
            );
            0
        }
        Err(message) => {
            eprintln!("{message}");
            2
        }
    }
}
