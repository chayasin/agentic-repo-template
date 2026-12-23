use super::*;

fn ids() -> Ids {
    Ids::standard()
}

#[test]
fn every_family_reads_in_both_forms_to_the_same_number() {
    let ids = ids();
    for (new, old) in [
        ("question-4", "Q-4"),
        ("req-12", "RQ-12"),
        ("lesson-3", "LS-3"),
        ("msg-20261218-30", "R-20261218-30"),
        ("adr-11", "ADR-0011"),
        ("design-61", "D-61"),
    ] {
        assert!(ids.same(new, old), "{new} and {old}");
        assert!(ids.same(old, new), "{old} and {new}");
    }
}

#[test]
fn other_numbers_other_families_and_two_kinds_differ() {
    let ids = ids();
    assert!(!ids.same("question-4", "Q-5"));
    assert!(!ids.same("req-4", "Q-4"));
    assert!(!ids.same("msg-20261218-30", "R-20261219-30"));
    assert!(!ids.same("feat-71", "design-71"));
    assert!(!ids.same("D-5", "B-5"));
}

#[test]
fn only_listed_words_are_ids_so_prose_is_not() {
    let ids = ids();
    for text in [
        "phase-2",
        "utf-8",
        "S-4",
        "feat-07",
        "msg-2026-1",
        "question-x",
        "adr",
    ] {
        assert!(ids.parse(text).is_none(), "{text}");
    }
    assert!(ids.parse("ADR-0011").is_some_and(|id| id.n == 11 && id.old));
    assert!(ids.parse("adr-0011").is_none());
}

#[test]
fn a_reserved_word_is_never_a_task_word() {
    let mut ids = ids();
    ids.words.push("req".into());
    assert_eq!(ids.parse("req-5").map(|i| i.family), Some(Family::Req));
}

#[test]
fn the_old_form_is_what_is_written_today() {
    let ids = ids();
    assert_eq!(ids.old_form("adr-11"), "ADR-0011");
    assert_eq!(ids.old_form("msg-20261218-30"), "R-20261218-30");
    assert_eq!(ids.old_form("question-4"), "Q-4");
    assert_eq!(ids.old_form("Q-4"), "Q-4");
    assert_eq!(ids.old_form("phase-2"), "phase-2");
}

fn rows(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).into(), (*b).into()))
        .collect()
}

fn pick(ids: &Ids, want: &str, items: &[(String, String)]) -> Result<Option<usize>, String> {
    ids.pick(want, items, |t| (t.0.as_str(), t.1.as_str()))
}

#[test]
fn pick_prefers_the_exact_id_or_alias_then_a_single_loose_match() {
    let ids = ids();
    let items = rows(&[("D-61", ""), ("design-62", "D-62"), ("D-63", "")]);
    assert_eq!(pick(&ids, "design-61", &items), Ok(Some(0)));
    assert_eq!(pick(&ids, "D-62", &items), Ok(Some(1)));
    assert_eq!(pick(&ids, "d-63", &items), Ok(None));
    assert_eq!(pick(&ids, "feat-9", &items), Ok(None));
    let twins = rows(&[("D-5", ""), ("B-5", "")]);
    assert_eq!(pick(&ids, "design-5", &twins), Ok(Some(0)));
    assert_eq!(pick(&ids, "later-5", &twins), Ok(None));
    assert_eq!(pick(&ids, "B-5", &twins), Ok(Some(1)));
    let twice = rows(&[("D-7", ""), ("D-7", "")]);
    assert_eq!(pick(&ids, "D-7", &twice), Ok(Some(0)));
    assert!(pick(&ids, "design-7", &twice).is_err());
}

#[test]
fn only_exact_case_is_an_id() {
    let ids = ids();
    for text in [
        "d-97",
        "Design-97",
        "QUESTION-2",
        "q-2",
        "Msg-20261218-1",
        "adr-0011",
    ] {
        assert!(ids.parse(text).is_none(), "{text}");
    }
    for text in ["design-97", "D-97", "question-2", "Q-2"] {
        assert!(ids.parse(text).is_some(), "{text}");
    }
    assert!(!ids.same("design-97", "d-97"));
}

#[test]
fn a_task_word_pairs_with_its_own_letter_only() {
    let ids = ids();
    assert!(ids.same("design-97", "D-97"));
    assert!(!ids.same("build-97", "D-97"));
    assert!(!ids.same("later-97", "D-97"));
    assert!(!ids.same("feat-97", "D-97"));
    assert!(ids.same("build-5", "B-5"));
    assert!(!ids.same("design-5", "B-5"));
}

#[test]
fn spellings_give_the_other_form_of_any_id() {
    let ids = ids();
    assert_eq!(
        ids.spellings("msg-20261218-35"),
        ["msg-20261218-35", "R-20261218-35"]
    );
    assert_eq!(
        ids.spellings("R-20261218-35"),
        ["R-20261218-35", "msg-20261218-35"]
    );
    assert_eq!(ids.spellings("D-97"), ["D-97", "design-97"]);
    assert_eq!(ids.spellings("feat-9"), ["feat-9"]);
    assert_eq!(ids.spellings("ADR-0011"), ["ADR-0011", "adr-11"]);
}
