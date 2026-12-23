use super::super::{Repo, git, kept};
use super::Hit;
use std::path::Path;

pub const TIER_ZERO_ITEMS: usize = 3;

struct Delta {
    items: usize,
    net: i64,
}

fn delta(diff: &str) -> Delta {
    let (mut added, mut removed, mut items_in, mut items_out) = (0i64, 0i64, 0, 0);
    let hunks = diff.lines().skip_while(|l| !l.starts_with("@@"));
    for line in hunks {
        if let Some(rest) = line.strip_prefix('+') {
            added += 1;
            items_in += usize::from(rest.trim_start().starts_with("- "));
        } else if let Some(rest) = line.strip_prefix('-') {
            removed += 1;
            items_out += usize::from(rest.trim_start().starts_with("- "));
        }
    }
    Delta {
        items: items_in.max(items_out),
        net: added - removed,
    }
}

fn staged(args: &[&str]) -> String {
    crate::branch::git::staged(Path::new("."), args).unwrap_or_default()
}

fn reviewing_roles(repo: &Repo) -> Vec<String> {
    let folder = crate::workkinds::folder(repo.settings);
    let names = std::fs::read_dir(repo.root.join(&folder))
        .into_iter()
        .flatten()
        .flatten();
    names
        .filter_map(|e| {
            let file = format!("{folder}/{}", e.file_name().to_string_lossy());
            let text = std::fs::read_to_string(e.path()).ok()?;
            crate::workkinds::parse(&file, &text).ok()
        })
        .flat_map(|k| k.steps)
        .filter(|s| s.gate == "just review")
        .map(|s| s.role)
        .collect()
}

fn capped(repo: &Repo, base: &str, path: &str) -> Option<String> {
    git::show(base, path)?;
    let change = delta(&staged(&[
        "diff",
        "--cached",
        "-U0",
        "--no-renames",
        base,
        "--",
        path,
    ]));
    if change.items > TIER_ZERO_ITEMS {
        return Some(format!(
            "a Tier 0 change of {} items in one file, past {TIER_ZERO_ITEMS} (self-change)",
            change.items
        ));
    }
    let aim = repo.settings.structure.lengths.aim;
    let lines = staged(&["show", &format!(":{path}")]).lines().count();
    (lines >= aim && change.net > 0).then(|| {
        format!(
            "a Tier 0 change grows a file at its aim of {aim} lines by {}",
            change.net
        )
    })
}

pub fn hits(repo: &Repo) -> Vec<Hit> {
    let Some(base) = kept::fork_point(&repo.settings.branches.main) else {
        return Vec::new();
    };
    let folder = crate::roles::folder(repo.settings);
    let names = staged(&[
        "diff",
        "--cached",
        "--name-only",
        "--no-renames",
        &base,
        "--",
        &folder,
    ]);
    let reviewers = reviewing_roles(repo);
    let mut found = Vec::new();
    for path in names
        .lines()
        .filter(|p| p.ends_with(".md") && !p.ends_with("README.md"))
    {
        let stem = path
            .rsplit('/')
            .next()
            .unwrap_or(path)
            .trim_end_matches(".md");
        if reviewers.iter().any(|r| r == stem) {
            let what = format!(
                "the {stem} role reviews, so a change to its own file is not reviewed by it"
            );
            found.push((path.to_owned(), what));
        }
        found.extend(capped(repo, &base, path).map(|what| (path.to_owned(), what)));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_count_list_lines_and_a_changed_one_counts_once() {
        let diff =
            "--- a/r.md\n+++ b/r.md\n@@ -3 +3,2 @@\n-- old line\n+- new line\n+- another\n+plain\n";
        let found = delta(diff);
        assert_eq!(found.items, 2);
        assert_eq!(found.net, 2);
    }
}
