use super::*;

const FEAT: &str = "---\nname: feat\ndescription: D.\nbranchType: feature\nsteps:\n  - { role: builder, gate: just check }\n  - { role: reviewer, gate: just review }\nsections: [Brief]\n---\n# feat\n";

fn settings() -> Settings {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let path = Path::new(&manifest).join("../../docs/conventions/settings.yaml");
    Settings::parse(&std::fs::read_to_string(path).expect("settings")).expect("parse")
}

fn put(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    std::fs::write(full, text).expect("write");
}

#[test]
fn a_kind_file_gives_its_branch_type_steps_and_sections() {
    let kind = parse("docs/workflow/kinds/feat.md", FEAT).expect("kind");
    assert_eq!(kind.branch_type, "feature");
    assert_eq!(kind.steps[1].role, "reviewer");
    assert_eq!(kind.steps[1].gate, "just review");
    assert_eq!(kind.sections, ["Brief"]);
    let plain =
        "---\nname: fix\ndescription: D.\nsteps:\n  - { role: builder, gate: just check }\n---\n";
    let fix = parse("fix.md", plain).expect("kind");
    assert_eq!(fix.branch_type, "fix");
    assert!(fix.sections.is_empty());
}

#[test]
fn a_kind_file_without_a_header_or_with_a_bad_step_is_refused() {
    assert!(parse("x.md", "# x\n").is_err());
    let no_gate = "---\nname: x\nsteps:\n  - { role: builder }\n---\n";
    assert!(parse("x.md", no_gate).is_err());
}

#[test]
fn a_kind_with_no_file_branches_by_its_name_and_a_task_without_a_kind_by_its_word() {
    let dir = tempfile::tempdir().expect("tempdir");
    let s = settings();
    put(dir.path(), "docs/workflow/kinds/feat.md", FEAT);
    assert_eq!(
        find(dir.path(), &s, "feat").expect("feat").branch_type,
        "feature"
    );
    assert_eq!(
        find(dir.path(), &s, "spike").expect("spike").branch_type,
        "spike"
    );
    assert_eq!(of_task(&s, "docs", "feat-3"), "docs");
    assert_eq!(of_task(&s, "", "fix-3"), "fix");
    assert_eq!(of_task(&s, "", "D-3"), s.tasks.default_kind);
}

#[test]
fn the_branch_types_are_every_kind_files_and_the_old_work_types() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut s = settings();
    s.branches.work_types = vec!["chore".into()];
    put(dir.path(), "docs/workflow/kinds/feat.md", FEAT);
    put(
        dir.path(),
        "docs/workflow/kinds/fix.md",
        "---\nname: fix\nsteps: []\n---\n",
    );
    assert_eq!(branch_types(dir.path(), &s), ["chore", "feature", "fix"]);
}

#[test]
fn a_new_tasks_body_gains_each_section_of_its_kind_it_does_not_hold() {
    let kind = parse("feat.md", FEAT).expect("kind");
    assert_eq!(
        kind.with_sections("# feat-1 — T\n\nWords.\n"),
        "# feat-1 — T\n\nWords.\n\n## Brief\n\nTo write before the task starts.\n"
    );
    let held = "# feat-1 — T\n\n## Brief\n\nRole: builder.\n";
    assert_eq!(kind.with_sections(held), held);
    assert_eq!(Kind::plain("fix").with_sections("# x\n"), "# x\n");
}
