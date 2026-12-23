use crate::common::{repo, write};
use crate::support::*;
use std::fs;
use std::path::Path;

fn commit(root: &Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "more"]);
}

fn check(root: &Path) -> String {
    repo(root, &["check"]).1
}

#[test]
fn a_busy_month_opens_day_folders_and_its_map_stays_under_the_limit() {
    let dir = records();
    let root = dir.path();
    let month = root.join(dated("records/tasks", ""));
    ok(root, &["task", "M1", "First", "--kind", "feat"]);
    let made = files_in(&month);
    let first = made.iter().find(|p| !p.ends_with("README.md"));
    let words = fs::read_to_string(first.expect("task")).expect("read");
    let id = words
        .lines()
        .find_map(|l| l.strip_prefix("id: \"")?.strip_suffix('"'))
        .expect("id");
    for n in 500..604 {
        let copy = words.replace(id, &format!("feat-{n}"));
        fs::write(month.join(format!("feat-{n}-first.md")), copy).expect("write");
    }
    repo(root, &["lists"]);
    commit(root);
    for n in 0..3 {
        ok(
            root,
            &["task", "M1", &format!("More {n}"), "--kind", "feat"],
        );
    }
    let days: Vec<_> = fs::read_dir(&month)
        .expect("dir")
        .flatten()
        .filter(|e| e.path().is_dir())
        .collect();
    assert_eq!(days.len(), 1);
    assert_eq!(files_in(&days[0].path()).len(), 4);
    let map = fs::read_to_string(month.join("README.md")).expect("map");
    assert!(
        map.lines().count() <= 150 && map.contains("/README.md) — 3 tasks"),
        "{map}"
    );
    let out = check(root);
    assert!(
        !out.contains("  S-4") && !out.contains("not in records/tasks/2"),
        "{out}"
    );
}

#[test]
fn a_dated_month_past_its_room_lists_its_own_files_and_links_the_days() {
    let dir = records();
    let root = dir.path();
    let adr = |n: usize, at: &str, day: &str| {
        write(
            root,
            &format!("docs/adr/2026/11/{at}adr-{n}-t.md"),
            &format!(
                "---\nid: \"adr-{n}\"\ndate: \"2026-11-{day}\"\nstatus: \"proposed\"\nsummary: \"T{n}\"\n---\n# adr-{n} — T{n}\n"
            ),
        );
    };
    for n in 1..=60 {
        adr(n, "", "02");
    }
    for n in 61..=105 {
        adr(n, "03/", "03");
    }
    repo(root, &["lists"]);
    let map = || fs::read_to_string(root.join("docs/adr/2026/11/README.md")).expect("map");
    assert_eq!(map().matches("| [").count(), 106, "{}", map());
    adr(106, "03/", "03");
    repo(root, &["lists"]);
    let long = map();
    assert!(
        long.contains("| [2026-11-03](03/README.md) | 46 decisions |"),
        "{long}"
    );
    assert_eq!(long.matches("| [").count(), 61, "{long}");
    let out = check(root);
    assert!(!out.contains("not in docs/adr/2026/11"), "{out}");
}
