use crate::support::*;
use std::fs;
use std::path::Path;

pub(crate) fn capture(root: &Path, json: &str) {
    let out = run(root, &["capture"], Some(json));
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), "");
}

pub(crate) fn flush(root: &Path) -> String {
    let out = run(root, &["request", "--flush"], None);
    assert!(out.status.success(), "{}", text(&out.stderr));
    text(&out.stderr)
}

pub(crate) fn inbox(root: &Path) -> String {
    let mut names: Vec<_> = fs::read_dir(root.join(".git/repo-inbox"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.path())
        .collect();
    names.sort();
    names
        .iter()
        .map(|p| fs::read_to_string(p).unwrap_or_default())
        .collect()
}

pub(crate) fn day_files(root: &Path) -> Vec<String> {
    let all = git(root, &["ls-files", "records/requests"]);
    all.lines()
        .filter(|l| l.contains("-day.md"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_manual_request_is_captured_and_flushed_into_the_days_file_word_for_word() {
    let dir = records();
    let root = dir.path();
    let words = "NO I SAID NO\n  twice  ";
    let out = run(root, &["request"], Some(words));
    assert!(out.status.success(), "{}", text(&out.stderr));
    let path = written(&text(&out.stdout));
    let date = &path.rsplit('/').next().expect("name")[..10];
    let (year, month) = (&date[..4], &date[5..7]);
    assert_eq!(
        path,
        format!("records/requests/{year}/{month}/{date}-0-day.md")
    );
    let file = fs::read_to_string(root.join(&path)).expect("read");
    let id = format!("msg-{}-1", date.replace('-', ""));
    assert!(file.starts_with(&format!(
        "---\ndate: \"{date}\"\norder: 0\nmessages: 1\n---\n## {id} · "
    )));
    assert!(
        file.ends_with(&format!("\n\n```\n{words}\n```\n")),
        "{file}"
    );
    assert_eq!(subject(root), format!("records: {id}"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    assert_eq!(inbox(root), "");
    let month_map =
        fs::read_to_string(root.join(format!("records/requests/{year}/{month}/README.md")));
    let month_map = month_map.expect("month map");
    assert!(month_map.contains("| 1 session | 1 |"), "{month_map}");
    assert!(month_map.contains("| NO I SAID NO |"), "{month_map}");
}

#[test]
fn a_hook_only_appends_to_the_inbox_and_a_flush_files_it_under_the_sessions_counter() {
    let dir = records();
    let root = dir.path();
    let session = written(&ok(root, &["session", "first", "The first"]));
    let name = session.rsplit('/').next().expect("name").to_owned();
    capture(root, r#"{"session_id":"s","prompt":"one\n"}"#);
    capture(root, r#"{"session_id":"s","prompt":"two"}"#);
    assert_eq!(inbox(root).lines().count(), 2);
    assert_eq!(
        subject(root),
        format!("records: session {} opened", name.trim_end_matches(".md"))
    );
    flush(root);
    let files = git(root, &["ls-files", "records/requests"]);
    let file = files
        .lines()
        .find(|l| l.ends_with(&name))
        .expect("session file");
    let body = fs::read_to_string(root.join(file)).expect("read");
    let stamp = name[..10].replace('-', "");
    assert!(body.starts_with(&format!(
        "---\ndate: \"{}\"\norder: 1\nmessages: 2\n---\n",
        &name[..10]
    )));
    assert!(
        body.contains(&format!("## msg-{stamp}-1 · "))
            && body.contains(&format!("## msg-{stamp}-2 · "))
    );
    assert!(body.ends_with("\n\n```\ntwo\n```\n"), "{body}");
    assert_eq!(body.matches(" · hook\n").count(), 2, "{body}");
    assert_eq!(
        subject(root),
        format!("records: msg-{stamp}-1 to msg-{stamp}-2")
    );
    assert_eq!(inbox(root), "");
}

#[test]
fn a_fake_heading_in_the_words_cannot_shift_the_counter_and_the_words_stay_byte_for_byte() {
    let dir = records();
    let root = dir.path();
    let words = "before\n## R-20990101-9 · 10:00\n```\ncode\n```\nafter\n";
    let json = format!(r#"{{"prompt":{}}}"#, serde_json_like(words));
    capture(root, &json);
    capture(root, r#"{"prompt":"second"}"#);
    flush(root);
    let file = day_files(root).pop().expect("file");
    let body = fs::read_to_string(root.join(&file)).expect("read");
    assert!(body.contains(&format!("\n````\n{words}````\n")), "{body}");
    assert!(body.contains("messages: 2\n"), "{body}");
    let stamp = file.rsplit('/').next().expect("n")[..10].replace('-', "");
    assert!(body.contains(&format!("## msg-{stamp}-2 · ")), "{body}");
    assert!(!body.contains(&format!("msg-{stamp}-3")), "{body}");
}

fn serde_json_like(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

#[test]
fn a_lone_surrogate_becomes_the_replacement_character_and_nothing_else_changes() {
    let dir = records();
    let root = dir.path();
    capture(root, r#"{"prompt":"a\ud83dz é"}"#);
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(body.ends_with("\n\n```\na\u{FFFD}z é\n```\n"), "{body}");
}

#[test]
fn a_hook_is_not_held_up_by_the_records_lock() {
    let dir = records();
    let root = dir.path();
    let held = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(root.join(".git/repo-records.flock"))
        .expect("lock file");
    held.lock().expect("lock");
    let started = std::time::Instant::now();
    capture(root, r#"{"prompt":"while locked"}"#);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(inbox(root).lines().count(), 1);
    drop(held);
}

#[test]
fn six_hooks_at_once_lose_nothing() {
    let dir = records();
    let root = dir.path().to_path_buf();
    let workers: Vec<_> = (0..6)
        .map(|n| {
            let root = root.clone();
            std::thread::spawn(move || capture(&root, &format!(r#"{{"prompt":"message {n}"}}"#)))
        })
        .collect();
    workers.into_iter().for_each(|w| w.join().expect("join"));
    let got = inbox(&root);
    assert_eq!(got.lines().count(), 6, "{got}");
    for n in 0..6 {
        assert!(got.contains(&format!("message {n}\"")), "{got}");
    }
    flush(&root);
    assert_eq!(inbox(&root), "");
    let body = fs::read_to_string(root.join(day_files(&root).pop().expect("file"))).expect("read");
    assert!(body.contains("messages: 6\n"));
}

#[test]
fn a_capture_during_a_flush_is_in_that_commit_or_waits_for_the_next_and_is_never_lost() {
    let dir = records();
    let root = dir.path().to_path_buf();
    let mut sent = 0;
    for round in 0..12 {
        let flusher = {
            let root = root.clone();
            std::thread::spawn(move || {
                run(&root, &["request", "--flush"], None);
            })
        };
        for n in 0..4 {
            capture(
                &root,
                &format!(r#"{{"prompt":"round {round} number {n}"}}"#),
            );
            sent += 1;
        }
        flusher.join().expect("join");
    }
    flush(&root);
    assert_eq!(inbox(&root), "");
    let body = fs::read_to_string(root.join(day_files(&root).pop().expect("file"))).expect("read");
    assert!(body.contains(&format!("messages: {sent}\n")), "{body}");
    for round in 0..12 {
        for n in 0..4 {
            let one = format!("\nround {round} number {n}\n");
            assert_eq!(body.matches(&one).count(), 1, "{one}");
        }
    }
}

#[test]
fn a_failing_commit_puts_every_message_back_and_leaves_the_files_as_they_were() {
    let dir = records();
    let root = dir.path();
    capture(root, r#"{"prompt":"keep me"}"#);
    let hook = root.join(".git/hooks/commit-msg");
    fs::create_dir_all(hook.parent().expect("dir")).expect("dir");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("hook");
    git(root, &["config", "core.hooksPath", ".git/hooks"]);
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("chmod");
    let said = text(&run(root, &["request", "--flush"], None).stderr);
    assert!(said.contains("stay in the inbox"), "{said}");
    assert!(inbox(root).contains("keep me"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    assert!(day_files(root).is_empty());
    fs::remove_file(&hook).expect("rm");
    flush(root);
    assert_eq!(day_files(root).len(), 1);
    assert_eq!(inbox(root), "");
}

#[test]
fn a_flush_commits_only_the_request_paths_even_with_other_changes_on_main() {
    let dir = records();
    let root = dir.path();
    fs::write(root.join("docs/status.md"), "# Status\n\nEdited.\n").expect("edit");
    capture(root, r#"{"prompt":"kept"}"#);
    flush(root);
    assert!(subject(root).starts_with("records: msg-"));
    assert_eq!(git(root, &["status", "--porcelain"]), "M docs/status.md");
}

#[test]
fn a_hook_that_cannot_write_the_inbox_keeps_the_line_beside_it_and_a_flush_files_the_prompt_only() {
    let dir = records();
    let root = dir.path();
    fs::write(root.join(".git/repo-inbox"), "in the way").expect("block");
    capture(root, r#"{"session_id":"s","cwd":"/x","prompt":"fallback"}"#);
    capture(root, "not json at all");
    let kept = fs::read_to_string(root.join(".git/repo-inbox.fallback.jsonl")).expect("fallback");
    assert!(kept.contains("fallback"));
    let said = text(&run(root, &["request", "--flush"], None).stdout);
    assert!(said.contains("repo-inbox.fallback.jsonl"), "{said}");
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(body.ends_with("\n\n```\nfallback\n```\n"), "{body}");
    assert!(
        !body.contains("session_id") && !body.contains("cwd"),
        "{body}"
    );
    let left = fs::read_to_string(root.join(".git/repo-inbox.fallback.jsonl")).expect("left");
    assert!(
        left.contains("not json at all") && !left.contains("\"prompt\""),
        "{left}"
    );
    let checked = text(&run(root, &["check"], None).stdout);
    assert!(checked.contains("S-9 warn"), "{checked}");
    assert!(checked.contains("file them by hand"), "{checked}");
    assert!(!checked.contains("run `just request --flush`"), "{checked}");
}

#[test]
fn raw_hook_json_without_a_time_is_filed_by_a_flush_and_the_fallback_file_goes() {
    let dir = records();
    let root = dir.path();
    fs::write(
        root.join(".git/repo-inbox.fallback.jsonl"),
        "{\"session_id\":\"s\",\"prompt\":\"raw one\\n\"}\n",
    )
    .expect("fallback");
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    fs::File::options()
        .write(true)
        .open(root.join(".git/repo-inbox.fallback.jsonl"))
        .expect("open")
        .set_modified(old)
        .expect("mtime");
    flush(root);
    let file = day_files(root).pop().expect("file");
    assert!(file.contains("2023-11-14"), "{file}");
    let body = fs::read_to_string(root.join(file)).expect("read");
    assert!(body.contains("· 22:13 · hook\n"), "{body}");
    assert!(body.ends_with("\n\n```\nraw one\n```\n"), "{body}");
    assert!(!root.join(".git/repo-inbox.fallback.jsonl").exists());
}

#[test]
fn a_hook_from_a_work_branch_goes_to_the_shared_inbox_and_files_in_the_main_checkout() {
    let dir = records();
    let root = dir.path();
    let outside = tempfile::tempdir().expect("tempdir");
    let work = outside.path().join("work");
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature/x",
            work.to_str().expect("path"),
        ],
    );
    capture(&work, r#"{"prompt":"from a branch"}"#);
    assert!(inbox(root).contains("from a branch"));
    flush(&work);
    assert!(
        subject(root).starts_with("records: msg-"),
        "{}",
        subject(root)
    );
    assert_eq!(git(&work, &["status", "--porcelain"]), "");
    assert_eq!(subject(&work), "base");
}

#[test]
fn a_request_with_nothing_piped_in_is_refused_and_changes_nothing() {
    let dir = records();
    let root = dir.path();
    let out = run(root, &["request"], Some("  \n"));
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("just request"));
    assert_eq!(subject(root), "base");
}
