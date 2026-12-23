use crate::requests::{capture, day_files, flush, inbox};
use crate::support::*;
use std::fs;
use std::path::Path;

fn say(root: &Path, words: &str) -> std::process::Output {
    run(root, &["request"], Some(words))
}

fn recorded(root: &Path) -> usize {
    let file = day_files(root).pop().map(|f| root.join(f));
    let body = file.map_or(String::new(), |f| fs::read_to_string(f).unwrap_or_default());
    body.matches("## msg-").count()
}

#[test]
fn a_request_identical_to_a_recent_message_is_refused_and_nothing_is_recorded() {
    let dir = records();
    let root = dir.path();
    assert!(say(root, "stop doing that\n").status.success());
    let before = git(root, &["rev-parse", "HEAD"]);
    let again = say(root, "stop doing that\n");
    assert!(!again.status.success());
    let why = text(&again.stderr);
    assert!(why.contains("one of the last 5 messages"), "{why}");
    assert!(why.contains("just request --again"), "{why}");
    assert_eq!(git(root, &["rev-parse", "HEAD"]), before);
    assert_eq!(recorded(root), 1);
    assert_eq!(inbox(root), "");
}

#[test]
fn a_repeat_of_a_message_waiting_in_the_inbox_is_refused_too() {
    let dir = records();
    let root = dir.path();
    capture(root, r#"{"session_id":"s","prompt":"said mid-turn"}"#);
    let again = say(root, "said mid-turn");
    assert!(!again.status.success(), "{}", text(&again.stderr));
}

#[test]
fn a_message_that_is_no_longer_among_the_last_five_may_be_said_again() {
    let dir = records();
    let root = dir.path();
    for n in 0..6 {
        assert!(say(root, &format!("message {n}")).status.success());
    }
    assert!(!say(root, "message 5").status.success());
    assert!(say(root, "message 0").status.success());
    assert_eq!(recorded(root), 7);
}

#[test]
fn the_hook_records_a_repeated_prompt_and_still_exits_zero() {
    let dir = records();
    let root = dir.path();
    assert!(say(root, "yes").status.success());
    capture(root, r#"{"session_id":"s","prompt":"yes"}"#);
    flush(root);
    assert_eq!(recorded(root), 2);
}

#[test]
fn again_records_a_repeat_the_owner_really_said() {
    let dir = records();
    let root = dir.path();
    assert!(say(root, "yes").status.success());
    assert!(!say(root, "yes").status.success());
    let out = run(root, &["request", "--again"], Some("yes"));
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(recorded(root), 2);
}
