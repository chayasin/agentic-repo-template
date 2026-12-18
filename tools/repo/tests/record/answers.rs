use crate::support::*;
use std::fs;
use std::path::Path;

fn inbox(root: &Path) -> String {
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

fn capture_answers(root: &Path, json: &str) {
    let out = run(root, &["capture-answers"], Some(json));
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn question_tool_answers_are_filed_word_for_word_from_the_response_or_the_input() {
    let dir = records();
    let root = dir.path();
    capture_answers(
        root,
        r#"{"session_id":"s","tool_name":"AskUserQuestion","tool_input":{"questions":[{"question":"Which colour?","header":"Colour","multiSelect":false,"options":[{"label":"Blue","description":"The cold one"},{"label":"Red"}]},{"question":"Which size?","options":[]}]},"tool_response":{"questions":[],"answers":{"Which size?":"Large, \"XL\"","Which colour?":"Blue"},"annotations":{"Which colour?":{"notes":"not too dark"}}}}"#,
    );
    capture_answers(
        root,
        r#"{"tool_input":{"questions":[{"question":"Ship it?"}],"answers":{"Ship it?":["Yes","Later"]}},"tool_response":null}"#,
    );
    capture_answers(
        root,
        r#"{"tool_input":{"questions":[{"question":"Why?"}]},"tool_response":"User has answered your questions: \"Why?\"=\"Because\"."}"#,
    );
    capture_answers(
        root,
        r#"{"tool_input":{"questions":[{"question":"Skipped?"}]},"tool_response":null}"#,
    );
    capture_answers(root, "not json");
    assert_eq!(inbox(root).lines().count(), 3, "{}", inbox(root));
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(
        body.contains("Question: Which colour?\nHeader: Colour\nOptions:\n- Blue: The cold one\n- Red\nAnswer: Blue\nNotes: not too dark\n\nQuestion: Which size?\nOptions:\nAnswer: Large, \"XL\"\n"),
        "{body}"
    );
    assert!(
        body.contains("Question: Ship it?\nAnswer: Yes, Later\n"),
        "{body}"
    );
    assert!(
        body.contains(
            "Question: Why?\n\nAnswers: User has answered your questions: \"Why?\"=\"Because\".\n"
        ),
        "{body}"
    );
    assert!(!body.contains("Skipped"), "{body}");
}

#[test]
fn the_answers_hook_exits_zero_on_garbage_and_with_no_binary() {
    use std::io::Write;
    let dir = records();
    let root = dir.path();
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let script = std::path::Path::new(&manifest).join("hooks/record-answers.sh");
    for input in ["", "not json", r#"{"tool_input":1}"#] {
        let mut child = std::process::Command::new("sh")
            .arg(&script)
            .env("CLAUDE_PROJECT_DIR", root)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .expect("spawn");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(input.as_bytes())
            .expect("write");
        assert!(child.wait().expect("wait").success());
    }
}

fn fallback(root: &Path) -> String {
    fs::read_to_string(root.join(".git/repo-inbox.fallback.jsonl")).unwrap_or_default()
}

#[test]
fn a_failed_store_keeps_the_rendered_answers_in_the_fallback_and_a_flush_files_them() {
    let dir = records();
    let root = dir.path();
    fs::write(root.join(".git/repo-inbox"), "in the way").expect("block");
    capture_answers(
        root,
        r#"{"tool_input":{"questions":[{"question":"Ship?","options":[{"label":"Yes","description":"now"}]}]},"tool_response":{"answers":{"Ship?":"Yes"}}}"#,
    );
    assert!(fallback(root).contains("Ship?"), "{}", fallback(root));
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(
        body.contains("Question: Ship?\nOptions:\n- Yes: now\nAnswer: Yes\n"),
        "{body}"
    );
    assert_eq!(fallback(root), "");
}

#[test]
fn unparsable_input_is_kept_raw_in_the_fallback() {
    let dir = records();
    let root = dir.path();
    capture_answers(root, "{broken json");
    assert!(
        fallback(root).contains("{broken json"),
        "{}",
        fallback(root)
    );
}

#[test]
fn a_2000_character_question_and_a_list_of_answers_are_both_recorded() {
    let dir = records();
    let root = dir.path();
    let long = "q".repeat(2000);
    capture_answers(
        root,
        &format!(
            r#"{{"tool_input":{{"questions":[{{"question":"{long}","options":[{{"label":"A","description":"first"}},{{"label":"B"}}]}}]}},"tool_response":{{"answers":{{"{long}":"A"}}}}}}"#
        ),
    );
    capture_answers(
        root,
        r#"{"tool_input":{"questions":[{"question":"Which?","options":[{"label":"A","description":"first"},{"label":"B","description":"second"}]}]},"tool_response":{"answers":[{"question":"Which?","selected":["A"]}]}}"#,
    );
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(body.contains(&format!("Question: {long}\n")), "{body}");
    assert!(body.contains("Answer: A\n"), "{body}");
    assert!(
        body.contains("Question: Which?\nOptions:\n- A: first\n- B: second\n"),
        "{body}"
    );
    assert!(
        body.contains(r#"Response: {"answers":[{"question":"Which?","selected":["A"]}]}"#),
        "{body}"
    );
}

#[test]
fn raw_hook_json_left_by_the_script_without_a_binary_is_filed_by_a_flush() {
    let dir = records();
    let root = dir.path();
    fs::write(
        root.join(".git/repo-inbox.fallback.jsonl"),
        "{\"tool_input\":{\"questions\":[{\"question\":\"Raw?\"}]},\"tool_response\":{\"answers\":{\"Raw?\":\"Yes\"}}}\n",
    )
    .expect("fallback");
    flush(root);
    let body = fs::read_to_string(root.join(day_files(root).pop().expect("file"))).expect("read");
    assert!(body.contains("Question: Raw?\nAnswer: Yes\n"), "{body}");
    assert_eq!(fallback(root), "");
}
