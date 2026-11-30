use super::*;

fn value(found: &[Field], key: &str) -> Option<String> {
    found.iter().find(|f| f.key == key).map(|f| f.value.clone())
}

#[test]
fn a_header_gives_scalars_lists_and_nulls_are_left_out() {
    let text = "---\nid: D-1\norder: 3\nresult: [a, b]\nnone:\nempty: []\n---\n# D-1 — T\n";
    let found = record_fields("task", text);
    assert_eq!(value(&found, "id").as_deref(), Some("D-1"));
    assert_eq!(value(&found, "order").as_deref(), Some("3"));
    let list: Vec<(i64, &str)> = found
        .iter()
        .filter(|f| f.key == "result")
        .map(|f| (f.idx, f.value.as_str()))
        .collect();
    assert_eq!(list, vec![(0, "a"), (1, "b")]);
    assert!(value(&found, "none").is_none() && value(&found, "empty").is_none());
    assert_eq!(value(&found, "#").as_deref(), Some("D-1 — T"));
    assert_eq!(value(&found, "lines").as_deref(), Some("8"));
    assert!(value(&record_fields("adr", text), "lines").is_none());
}

#[test]
fn a_session_keeps_its_now_and_a_question_its_sections() {
    let session =
        "---\ndate: 2026-11-30\n---\n# S\n\n## Did\n\nx\n\n## Now\n\nHere\nmore\n\n## Later\n";
    assert_eq!(
        value(&record_fields("session", session), "now").as_deref(),
        Some("Here\nmore")
    );
    let question = "---\nid: Q-1\n---\n# Q-1 — T\n\n## Now\n\nA\nB\n\n## Answer\n\nC\n";
    let found = record_fields("question", question);
    assert_eq!(value(&found, "## Now").as_deref(), Some("A\nB"));
    assert_eq!(value(&found, "## Answer").as_deref(), Some("C"));
}

#[test]
fn a_header_key_cannot_shadow_a_computed_row() {
    let clash = "---\nlines: 99\nnow: x\n\"#\": y\n---\n# T\n";
    let got = record_fields("session", clash);
    assert_eq!(value(&got, "lines").as_deref(), Some("6"));
    assert_eq!(value(&got, "#").as_deref(), Some("T"));
    assert_eq!(value(&got, "now").as_deref(), Some(""));
}

#[test]
fn unquoted_numbers_render_as_json_would() {
    let text = "---\na: 1e3\nb: 2.0\nc: 007\nd: 1.5\ne: -0\nf: 0x10\n---\n";
    let found = record_fields("task", text);
    let got: Vec<String> = ["a", "b", "c", "d", "e", "f"]
        .iter()
        .map(|k| value(&found, k).unwrap_or_default())
        .collect();
    assert_eq!(got, vec!["1000", "2", "7", "1.5", "0", "16"]);
}

#[test]
fn an_adr_title_is_the_text_after_the_number_and_other_kinds_are_not_read() {
    let found = record_fields("adr", "---\nid: ADR-0001\n---\n# ADR-0001 — Use it\n");
    assert_eq!(value(&found, "#").as_deref(), Some("Use it"));
    assert!(record_fields("doc", "---\nid: x\n---\n").is_empty());
}

#[test]
fn a_request_keeps_its_counter_and_the_first_line_past_the_fence() {
    let text = "---\ndate: \"2026-11-30\"\norder: 1\nmessages: 2\n---\n## R-20261130-1 · 10:02\n\n```\n\n  Make it blue.\nmore\n```\n\n## R-20261130-2 · 10:31\n\n```\nNo.\n```\n";
    let found = record_fields("request", text);
    assert_eq!(value(&found, "messages").as_deref(), Some("2"));
    assert_eq!(value(&found, "first").as_deref(), Some("Make it blue."));
}
