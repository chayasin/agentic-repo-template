use super::*;

fn filing(max_entries: usize) -> Filing {
    Filing {
        max_entries,
        page_lines: 150,
        max_slug: 60,
    }
}

#[test]
fn a_name_reads_in_the_old_and_the_new_form() {
    assert_eq!(parts("x/b-1234-the-button.md"), Some(("b".into(), 1234)));
    assert_eq!(parts("design-61-x.md"), Some(("design".into(), 61)));
    assert_eq!(number("question-4-which.md"), Some(4));
    assert_eq!(parts("m1-design.md"), None);
    assert_eq!(parts("answered-2026-11.md"), None);
    assert_eq!(parts("phase-2-x.md"), None);
    assert_eq!(parts("2026-11-30.md"), None);
    assert_eq!(id_of("d", 3), "D-3");
    assert_eq!(id_of("design", 61), "design-61");
}

#[test]
fn words_learned_later_are_read_and_filing_without_words_fails_loudly() {
    learn(vec!["zed".into()]);
    assert_eq!(parts("zed-3-a.md"), Some(("zed".into(), 3)));
    assert_eq!(parts("feat-4-a.md"), Some(("feat".into(), 4)));
    assert_eq!(parts("qux-3-a.md"), None);
    assert_eq!(id_of("fix", 5), "fix-5");
}

#[test]
#[should_panic(expected = "never learned")]
fn filing_before_the_words_are_learned_stops() {
    require(&None);
}

#[test]
fn a_record_is_filed_by_the_month_it_opened() {
    let root = tempfile::tempdir().expect("dir");
    let got = path_for(
        root.path(),
        &filing(200),
        "records/tasks",
        ("2026-12-18", "d-1-x.md"),
    );
    assert_eq!(got, "records/tasks/2026/12/d-1-x.md");
}

#[test]
fn a_month_at_the_limit_splits_by_day() {
    let root = tempfile::tempdir().expect("dir");
    let month = root.path().join("records/tasks/2026/12");
    std::fs::create_dir_all(&month).expect("dir");
    for n in 0..4 {
        std::fs::write(month.join(format!("d-{n}-x.md")), "").expect("file");
    }
    let f = filing(5);
    let first = dated_dir(root.path(), &f, "records/tasks", "2026-12-18");
    assert_eq!(first, "records/tasks/2026/12/18");
    std::fs::create_dir_all(root.path().join(&first)).expect("dir");
    let again = dated_dir(root.path(), &f, "records/tasks", "2026-12-18");
    assert_eq!(again, first);
}

#[test]
fn files_are_found_wherever_they_sit() {
    let root = tempfile::tempdir().expect("dir");
    for rel in [
        "d/0-999/0-99/d-3-a.md",
        "2026/12/18/design-70-b.md",
        "README.md",
    ] {
        let path = root.path().join("t").join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, "").expect("file");
    }
    let found = files_under(root.path(), "t");
    assert_eq!(
        found,
        ["2026/12/18/design-70-b.md", "d/0-999/0-99/d-3-a.md"]
    );
}

#[test]
fn the_days_after_a_split_stay_within_the_limit() {
    let root = tempfile::tempdir().expect("dir");
    let f = filing(20);
    for day in 10..=28 {
        for n in 0..3 {
            let date = format!("2026-02-{day}");
            let name = format!("d-{day}{n}-x.md");
            let path = path_for(root.path(), &f, "r", (&date, &name));
            std::fs::create_dir_all(root.path().join(&path).parent().expect("p")).expect("dir");
            std::fs::write(root.path().join(path), "").expect("file");
        }
    }
    let month = root.path().join("r/2026/02");
    assert!(std::fs::read_dir(&month).expect("dir").count() <= 20);
    assert!(month.join("28").is_dir());
}

#[test]
fn a_filed_record_is_in_its_month_or_its_day() {
    let rel = |p: &str| filed_rel("r", "2026-12-19", p);
    assert_eq!(rel("r/2026/12/a.md").as_deref(), Some("a.md"));
    assert_eq!(rel("r/2026/12/19/a.md").as_deref(), Some("19/a.md"));
    assert_eq!(rel("r/2026/12/18/a.md"), None);
    assert_eq!(rel("r/2026/11/a.md"), None);
}

#[test]
fn nothing_at_the_top_of_the_tasks_folder_is_a_task() {
    assert_eq!(task_parts("phase-2-first.md"), None);
    assert_eq!(task_parts("2026/12/feat-5-x.md"), Some(("feat".into(), 5)));
    let root = tempfile::tempdir().expect("dir");
    for rel in [
        "phase-2-first.md",
        "2026/12/feat-5-x.md",
        "d/0-999/0-99/d-3-y.md",
    ] {
        let path = root.path().join("t").join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, "").expect("file");
    }
    let found = task_files_under(root.path(), "t");
    assert_eq!(found, ["2026/12/feat-5-x.md", "d/0-999/0-99/d-3-y.md"]);
}

#[test]
fn a_month_splits_by_day_before_its_map_passes_the_page_limit() {
    let root = tempfile::tempdir().expect("dir");
    let month = root.path().join("records/tasks/2026/12");
    std::fs::create_dir_all(&month).expect("dir");
    let f = filing(200);
    let at = |date: &str| dated_dir(root.path(), &f, "records/tasks", date);
    for n in 0..103 {
        std::fs::write(month.join(format!("d-{n}-x.md")), "").expect("file");
    }
    assert_eq!(at("2026-12-31"), "records/tasks/2026/12");
    std::fs::write(month.join("d-103-x.md"), "").expect("file");
    assert_eq!(at("2026-12-31"), "records/tasks/2026/12/31");
}
