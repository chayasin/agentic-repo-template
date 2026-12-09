use crate::support::*;
use std::fs;
use std::path::Path;

fn flush(root: &Path) {
    let out = run(root, &["request", "--flush"], None);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

fn day_files(root: &Path) -> Vec<String> {
    git(root, &["ls-files", "records/requests"])
        .lines()
        .filter(|l| l.contains("-day.md"))
        .map(str::to_owned)
        .collect()
}

fn failing_commit_hook(root: &Path) -> std::path::PathBuf {
    let hook = root.join(".git/hooks/commit-msg");
    fs::create_dir_all(hook.parent().expect("dir")).expect("dir");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("hook");
    git(root, &["config", "core.hooksPath", ".git/hooks"]);
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("chmod");
    hook
}

#[test]
fn a_failed_flush_puts_every_fallback_line_back_and_a_late_line_is_never_lost() {
    let dir = records();
    let root = dir.path().to_path_buf();
    let beside = root.join(".git/repo-inbox.fallback.jsonl");
    fs::write(&beside, "{\"prompt\":\"first\"}\nnot json\n").expect("fallback");
    let hook = failing_commit_hook(&root);
    let said = text(&run(&root, &["request", "--flush"], None).stderr);
    assert!(said.contains("fallback inbox is kept"), "{said}");
    assert_eq!(
        fs::read_to_string(&beside).expect("kept"),
        "{\"prompt\":\"first\"}\nnot json\n"
    );
    fs::remove_file(&hook).expect("rm");
    let writer = {
        let beside = beside.clone();
        std::thread::spawn(move || {
            for n in 0..200 {
                let line = format!("{{\"prompt\":\"late {n}\"}}\n");
                crate::support::append_to(&beside, &line);
            }
        })
    };
    for _ in 0..20 {
        run(&root, &["request", "--flush"], None);
    }
    writer.join().expect("join");
    flush(&root);
    let mut filed = String::new();
    for file in day_files(&root) {
        filed.push_str(&fs::read_to_string(root.join(file)).expect("read"));
    }
    let left = fs::read_to_string(&beside).unwrap_or_default();
    for n in 0..200 {
        let one = format!("late {n}");
        let count = filed.matches(&format!("\n{one}\n")).count() + left.matches(&one).count();
        assert_eq!(count, 1, "{one}");
    }
    assert!(filed.contains("\nfirst\n"));
    assert!(left.contains("not json"));
}

#[test]
fn a_leftover_private_copy_from_a_killed_flush_is_counted_then_folded_in_and_filed() {
    let dir = records();
    let root = dir.path();
    let leftover = root.join(".git/repo-inbox.fallback.jsonl.filing-99999");
    fs::write(
        &leftover,
        "{\"prompt\":\"from a killed flush\"}\nnot json\n",
    )
    .expect("leftover");
    fs::write(
        root.join(".git/repo-inbox.fallback.jsonl"),
        "{\"prompt\":\"newer\"}\n",
    )
    .expect("fallback");
    let checked = text(&run(root, &["check"], None).stdout);
    assert!(checked.contains("S-9 warn"), "{checked}");
    assert!(checked.contains("2 message(s) wait"), "{checked}");
    assert!(checked.contains("1 leftover file(s)"), "{checked}");
    assert!(
        checked.contains("1 message(s)") && checked.contains("by hand"),
        "{checked}"
    );
    flush(root);
    assert!(!leftover.exists());
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(
        body.contains("\nfrom a killed flush\n") && body.contains("\nnewer\n"),
        "{body}"
    );
    let left = fs::read_to_string(root.join(".git/repo-inbox.fallback.jsonl")).expect("left");
    assert_eq!(left, "not json\n");
}

#[test]
fn leftovers_with_any_pid_are_filed_and_not_overwritten_by_the_next_flush() {
    let dir = records();
    let root = dir.path();
    let pid = std::process::id();
    let names = [
        format!(".git/repo-inbox.fallback.jsonl.filing-{pid}"),
        ".git/repo-inbox.fallback.jsonl.filing-1".to_owned(),
    ];
    for (n, name) in names.iter().enumerate() {
        fs::write(root.join(name), format!("{{\"prompt\":\"left {n}\"}}\n")).expect("plant");
    }
    fs::write(
        root.join(".git/repo-inbox.fallback.jsonl"),
        "{\"prompt\":\"current\"}\n",
    )
    .expect("fallback");
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    for want in ["left 0", "left 1", "current"] {
        assert!(body.contains(&format!("\n{want}\n")), "{want}\n{body}");
    }
    assert!(names.iter().all(|n| !root.join(n).exists()));
}
