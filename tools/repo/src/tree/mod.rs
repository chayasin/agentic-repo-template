mod filing;
pub mod links;
mod moving;
mod split;

use std::path::Path;

fn regrouped() -> i32 {
    eprintln!("regroup already ran: the repo is in the new layout; nothing was changed");
    2
}

pub fn run(command: &str, args: &[String]) -> i32 {
    let root = Path::new(".");
    let first = args.first().map_or("", String::as_str);
    let second = args.get(1).map_or("", String::as_str);
    let result = match command {
        "file-by-id" => filing::run(root, first == "--dry-run"),
        "move" if !second.is_empty() => moving::move_path(root, first, second),
        "split" if !first.is_empty() => split::split_doc(root, first),
        "regroup" => return regrouped(),
        _ => {
            println!("usage: move <from> <to> | split <doc> | regroup | file-by-id [--dry-run]");
            return 1;
        }
    };
    match result {
        Ok(changed) if command == "file-by-id" => {
            for line in changed {
                println!("{line}");
            }
            println!("next: commit with a Tree-Move: line; `just check` follows");
            0
        }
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
