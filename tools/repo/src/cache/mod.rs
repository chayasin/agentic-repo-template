mod key;

use key::{Inputs, key};
use std::path::{Path, PathBuf};
use std::process::Command;

const FOLDER: &str = ".index/check-cache";
const KEPT: usize = 200;

fn prune(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if kept.len() <= KEPT {
        return;
    }
    kept.sort();
    for (_, path) in &kept[..kept.len() - KEPT] {
        let _ = std::fs::remove_file(path);
    }
}

fn save(root: &Path, key: &str) {
    let folder = root.join(FOLDER);
    if std::fs::create_dir_all(&folder).is_ok() {
        let _ = std::fs::write(folder.join(key), "green\n");
        prune(&folder);
    }
}

pub fn run(args: &[String]) -> i32 {
    let root = Path::new(".");
    let inputs = Inputs::from_process(args);
    let before = inputs.as_ref().and_then(|i| key(root, i));
    if let Some(k) = before
        .as_deref()
        .filter(|k| root.join(FOLDER).join(k).is_file())
    {
        let part = args.first().map_or("all", String::as_str);
        println!(
            "just check {part}: green, cached for this tree and tool ({}); any change runs it again",
            &k[..12]
        );
        return 0;
    }
    let status = Command::new("just").arg("check-run").args(args).status();
    let code = status.map_or(1, |s| s.code().unwrap_or(1));
    if let Some(b) = before.filter(|_| code == 0)
        && inputs.as_ref().and_then(|i| key(root, i)).as_ref() == Some(&b)
    {
        save(root, &b);
    }
    code
}
