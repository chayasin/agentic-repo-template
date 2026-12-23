use crate::support::*;
use std::fs;

const FEAT: &str = "---\nname: feat\ndescription: Builds.\nbranchType: feature\nsteps:\n  - { role: builder, gate: just check }\n  - { role: reviewer, gate: just review }\nsections: [Brief]\n---\n# feat\n";

#[test]
fn a_task_is_named_by_its_kind_with_one_number_across_kinds() {
    let dir = records();
    let root = dir.path();
    let fix = ok(root, &["task", "M1", "Mend it", "--kind", "fix"]);
    assert!(
        fix.contains(&dated("records/tasks", "fix-2-mend-it.md")),
        "{fix}"
    );
    assert_eq!(subject(root), "records: fix-2 opened");
    let research = ok(root, &["task", "M1", "Try it", "--kind", "research"]);
    assert!(
        research.contains(&dated("records/tasks", "research-3-try-it.md")),
        "{research}"
    );
    let file =
        fs::read_to_string(root.join(dated("records/tasks", "fix-2-mend-it.md"))).expect("read");
    assert!(
        file.starts_with("---\nid: \"fix-2\"\nkind: \"fix\"\n"),
        "{file}"
    );
    assert!(file.contains("\n# fix-2 — Mend it\n"), "{file}");
}

#[test]
fn a_task_without_a_kind_takes_the_default_kind_and_an_unknown_kind_is_refused() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Plain"]);
    assert_eq!(subject(root), "records: feat-2 opened");
    let refused = fails(root, &["task", "M1", "Odd", "--kind", "wizardry"]);
    assert!(
        refused.contains("no kind wizardry; the kinds are"),
        "{refused}"
    );
    assert!(fails(root, &["task", "M1", "Odd", "--kind"]).contains("needs a value"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn a_parent_of_another_kind_becomes_a_goal_and_its_id_stays() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Mend it", "--kind", "fix"]);
    ok(root, &["task", "M1", "Child", "--parent", "fix-2"]);
    let goal =
        fs::read_to_string(root.join(dated("records/tasks", "fix-2-mend-it.md"))).expect("read");
    assert!(goal.contains("kind: \"goal\""), "{goal}");
    assert!(goal.starts_with("---\nid: \"fix-2\"\n"), "{goal}");
    ok(root, &["task", "M1", "Other", "--kind", "docs"]);
    ok(root, &["parent", "docs-4", "feat-3"]);
    let other =
        fs::read_to_string(root.join(dated("records/tasks", "docs-4-other.md"))).expect("read");
    assert!(other.contains("kind: \"goal\""), "{other}");
    assert!(!other.contains("kind: \"docs\""), "{other}");
}

#[test]
fn a_kind_taken_out_of_the_list_keeps_its_numbers_and_its_tasks_in_the_lists() {
    let dir = records();
    let root = dir.path();
    let spike = "---\nid: \"spike-105\"\nkind: \"spike\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"Try\"\nresult: \"\"\nfrom: []\nblocked_by: []\nopened: \"2026-12-18\"\n---\n# spike-105 — Try\n\nx\n";
    crate::common::write(root, "records/tasks/2026/12/spike-105-try.md", spike);
    crate::common::write(root, "docs/workflow/kinds/feat.md", FEAT);
    git(root, &["add", "-A"]);
    git(
        root,
        &["commit", "-q", "-m", "a kinds folder with one kind"],
    );
    let made = ok(root, &["task", "M1", "Next"]);
    assert!(made.contains("feat-106-next.md"), "{made}");
    assert!(fails(root, &["task", "M1", "Again", "--kind", "spike"]).contains("no kind spike"));
    let list = fs::read_to_string(root.join("records/tasks/m1-design.md")).expect("read");
    assert!(list.contains("spike-105"), "{list}");
}

#[test]
fn a_kind_taken_out_of_the_list_keeps_its_task_ids_known_to_related_and_find() {
    let dir = records();
    let root = dir.path();
    let spike = "---\nid: \"spike-105\"\nalias: \"D-105\"\nkind: \"spike\"\nmilestone: \"M1\"\nstate: \"done\"\ntitle: \"Try\"\nresult: \"\"\nfrom: []\nblocked_by: []\nopened: \"2026-12-18\"\ndone: \"2026-12-18\"\n---\n# spike-105 — Try\n\nx\n";
    crate::common::write(root, "records/tasks/2026/12/spike-105-try.md", spike);
    crate::common::write(root, "docs/workflow/kinds/feat.md", FEAT);
    crate::common::write(
        root,
        "docs/cites.md",
        "# Cites\n\nFrom spike-105, once D-105.\n",
    );
    git(root, &["add", "-A"]);
    git(
        root,
        &["commit", "-q", "-m", "a kind removed, its task cited"],
    );
    let related = ok(root, &["related", "spike-105"]);
    assert!(related.contains("spike-105-try.md"), "{related}");
    assert!(related.contains("docs/cites.md"), "{related}");
    let by_alias = ok(root, &["related", "D-105"]);
    assert!(by_alias.contains("docs/cites.md"), "{by_alias}");
    let found = ok(root, &["find", "spike-105"]);
    assert!(found.contains("spike-105-try.md"), "{found}");
    assert!(found.contains("docs/cites.md"), "{found}");
    assert!(fails(root, &["task", "M1", "Again", "--kind", "spike"]).contains("no kind spike"));
}

#[test]
fn a_new_task_holds_its_kinds_sections_and_next_names_its_first_steps_role() {
    let dir = records();
    let root = dir.path();
    crate::common::write(root, "docs/workflow/kinds/feat.md", FEAT);
    crate::common::write(
        root,
        "docs/workflow/kinds/fix.md",
        "---\nname: fix\ndescription: Mends.\nsteps:\n  - { role: docs, gate: just check }\n---\n# fix\n",
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "two kinds"]);
    ok(root, &["task", "M1", "Plain"]);
    ok(root, &["task", "M1", "Mend", "--kind", "fix"]);
    let plain =
        fs::read_to_string(root.join(dated("records/tasks", "feat-2-plain.md"))).expect("read");
    assert!(
        plain.ends_with("\n\n## Brief\n\nTo write before the task starts.\n"),
        "{plain}"
    );
    let mend =
        fs::read_to_string(root.join(dated("records/tasks", "fix-3-mend.md"))).expect("read");
    assert!(!mend.contains("## "), "{mend}");
    let next = ok(root, &["next", "5"]);
    let line = |id: &str| {
        next.lines()
            .find(|l| l.starts_with(id))
            .unwrap_or("")
            .to_owned()
    };
    assert!(
        line("feat-2").ends_with("next: builder, just check"),
        "{next}"
    );
    assert!(line("fix-3").ends_with("next: docs, just check"), "{next}");
}
