use crate::support::{committed, git, lines_of, new_settings, write};
use std::path::Path;

const KIND: &str = "---\nname: feat\nsteps:\n  - { role: builder, gate: just check }\n  - { role: reviewer, gate: just review }\n---\n# feat\n";
const ROLE: &str = "---\nname: builder\n---\n# builder\n\n- one\n- two\n";

pub fn recorded(root: &Path, place: &str, date: &str, heading: &str) {
    let (year, month) = (&date[..4], &date[5..7]);
    let path = format!("{place}/{year}/{month}/{date}-1-ask.md");
    let text = format!(
        "---\ndate: \"{date}\"\norder: 1\nmessages: 1\n---\n## {heading}\n\n```\nyes\n```\n"
    );
    git(root, &["checkout", "-q", "main"]);
    write(root, &path, &text);
    git(root, &["add", &path]);
    git(
        root,
        &[
            "commit",
            "-q",
            "-m",
            "records: the owner's message",
            "--",
            &path,
        ],
    );
}

fn gate(root: &Path, message: &str) -> Vec<String> {
    git(root, &["add", "-A"]);
    lines_of(root, Some(message), None, &["  S-26  "])
}

fn tree(settings: &str) -> tempfile::TempDir {
    let dir = committed(
        settings,
        &[
            ("justfile", "check:\n    true\n"),
            ("docs/workflow/kinds/feat.md", KIND),
            ("docs/roles/builder.md", ROLE),
            (
                "docs/roles/reviewer.md",
                "---\nname: reviewer\n---\n# reviewer\n",
            ),
            (
                "docs/adr/2026/12/adr-2-x.md",
                "---\nid: \"adr-2\"\nstatus: \"proposed\"\n---\n# x\n",
            ),
        ],
    );
    recorded(
        dir.path(),
        "records/requests",
        "2026-12-01",
        "msg-20261201-1 · 09:00 · hook",
    );
    recorded(
        dir.path(),
        "records/requests",
        "2026-12-02",
        "msg-20261202-1 · 09:00 · hand",
    );
    recorded(
        dir.path(),
        "records/requests",
        "2099-12-31",
        "msg-20991231-1 · 23:59 · hook",
    );
    git(dir.path(), &["checkout", "-q", "-b", "feature/feat-1-x"]);
    dir
}

fn without_gate(settings: &str) -> String {
    let from = settings.find("\nownerGated:").expect("ownerGated");
    let to = from + 1 + settings[from + 1..].find("\n\n").expect("end");
    format!("{}{}", &settings[..from], &settings[to..])
}

#[test]
fn a_gated_path_needs_a_hook_recorded_message_on_main_dated_before_the_commit() {
    let dir = tree(&new_settings());
    let root = dir.path();
    write(root, "justfile", "check:\n    false\n");
    let refused = |line: &str| gate(root, &format!("x\n\n{line}\n"));
    assert_eq!(refused("").len(), 1);
    assert!(refused("Owner-Approved: msg-20261202-1")[0].contains("by hand"));
    assert!(refused("Owner-Approved: msg-20991231-1")[0].contains("after the commit"));
    assert!(refused("Owner-Approved: msg-20261203-1")[0].contains("not a recorded message"));
    assert!(refused("Owner-Approved: records/requests/x.md")[0].contains("not a message ID"));
    assert!(refused("Owner-Approved: msg-20261201-1").is_empty());
    assert!(lines_of(root, None, None, &["  S-26  "]).is_empty());
}

#[test]
fn the_rule_that_judges_a_branch_is_mains_so_adding_or_relaxing_it_there_changes_nothing() {
    let dir = tree(&without_gate(&new_settings()));
    let root = dir.path();
    write(root, "docs/conventions/settings.yaml", &new_settings());
    write(root, "justfile", "check:\n    false\n");
    assert!(gate(root, "x\n").is_empty());
    let gated = tree(&new_settings());
    let root = gated.path();
    let excused = new_settings().replace(
        "exceptions:\n  description: A path a check skips, with the reason and a date to look again; past that date the check fails.\n  list: []",
        "exceptions:\n  description: A path a check skips, with the reason and a date to look again; past that date the check fails.\n  list: [{ check: S-26, path: justfile, until: \"2099-01-01\" }]",
    );
    assert_ne!(excused, new_settings());
    write(root, "docs/conventions/settings.yaml", &excused);
    write(root, "justfile", "check:\n    false\n");
    let found = gate(root, "x\n");
    assert!(
        found.iter().any(|l| l.starts_with("justfile  S-26")),
        "{found:?}"
    );
}

#[test]
fn an_adr_set_to_accepted_needs_the_line_and_a_proposed_one_does_not() {
    let dir = tree(&new_settings());
    let root = dir.path();
    let path = "docs/adr/2026/12/adr-2-x.md";
    write(
        root,
        path,
        "---\nid: \"adr-2\"\nstatus: \"proposed\"\n---\n# x, edited\n",
    );
    assert!(gate(root, "x\n").is_empty());
    write(
        root,
        path,
        "---\nid: \"adr-2\"\nstatus: \"accepted\"\n---\n# x\n",
    );
    assert_eq!(gate(root, "x\n").len(), 1);
    assert!(gate(root, "x\n\nOwner-Approved: msg-20261201-1\n").is_empty());
}

#[test]
fn a_role_file_change_past_three_items_or_to_a_reviewing_role_needs_the_line() {
    let dir = tree(&new_settings());
    let root = dir.path();
    write(
        root,
        "docs/roles/builder.md",
        &format!("{ROLE}- three\n- four\n- five\n"),
    );
    assert!(gate(root, "x\n").is_empty());
    write(
        root,
        "docs/roles/builder.md",
        &format!("{ROLE}- three\n- four\n- five\n- six\n"),
    );
    assert!(gate(root, "x\n")[0].contains("4 items"));
    write(root, "docs/roles/builder.md", ROLE);
    write(
        root,
        "docs/roles/reviewer.md",
        "---\nname: reviewer\n---\n# reviewer\n\n- look\n",
    );
    let found = gate(root, "x\n");
    assert!(found[0].contains("the reviewer role reviews"), "{found:?}");
    assert!(gate(root, "x\n\nOwner-Approved: msg-20261201-1\n").is_empty());
}

#[test]
fn a_check_profile_added_on_a_branch_turns_nothing_off_until_main_has_it() {
    let dir = tree(&new_settings());
    let root = dir.path();
    let poc = "    poc: { paths: [poc/], off: [S-4, S-12, S-17], reason: \"a POC's measure is its test\" }\n";
    let lab = "    lab: { paths: [lab/], off: [S-17], reason: \"a trial\" }\n";
    let added = new_settings().replace(poc, &format!("{poc}{lab}"));
    assert_ne!(added, new_settings());
    write(root, "docs/conventions/settings.yaml", &added);
    write(root, "lab/long.rs", &"fn a() {}\n".repeat(201));
    git(root, &["add", "-A"]);
    let found = lines_of(root, None, None, &["  S-17"]);
    assert!(
        found.iter().any(|l| l.starts_with("lab/long.rs")),
        "{found:?}"
    );
}
