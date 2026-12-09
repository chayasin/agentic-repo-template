use crate::common::{repo, write};
use crate::support::*;
use std::fs;
use std::path::Path;

fn task_text(id: &str, milestone: &str) -> String {
    let title = format!("T {id}");
    format!(
        "---\nid: \"{id}\"\nmilestone: \"{milestone}\"\nstate: \"open\"\ntitle: \"{title}\"\nresult: \"\"\nfrom: []\nblocked_by: []\n---\n# {id} — {title}\n\nx\n"
    )
}

fn commit(root: &Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "more"]);
}

fn set_flat(root: &Path, flat: bool) {
    let path = root.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&path).expect("s");
    let mut lines: Vec<String> = text
        .lines()
        .filter(|l| !l.starts_with("  flat:"))
        .map(str::to_owned)
        .collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("  pageLines:"))
        .expect("at");
    lines.insert(at + 1, format!("  flat: {flat}"));
    fs::write(path, lines.join("\n") + "\n").expect("w");
}

fn check(root: &Path) -> String {
    repo(root, &["check"]).1
}

#[test]
fn the_next_id_counts_every_range_and_the_new_file_goes_in_its_own() {
    let dir = records();
    let root = dir.path();
    write(
        root,
        "records/tasks/d/0-999/100-199/d-150-far.md",
        &task_text("D-150", "M1"),
    );
    commit(root);
    let out = ok(root, &["task", "M1", "After"]);
    assert!(
        out.contains("records/tasks/d/0-999/100-199/d-151-after.md"),
        "{out}"
    );
    write(
        root,
        "records/tasks/b/1000-1999/1200-1299/b-1234-x.md",
        &task_text("B-1234", "M2"),
    );
    commit(root);
    let out = ok(root, &["task", "M2", "Next"]);
    assert!(
        out.contains("records/tasks/b/1000-1999/1200-1299/b-1235-next.md"),
        "{out}"
    );
}

#[test]
fn done_finds_a_task_in_its_range_folder_and_the_range_map_lists_it() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Deep"]);
    ok(root, &["done", "D-2", "finished"]);
    let map = fs::read_to_string(root.join("records/tasks/d/0-999/0-99/README.md")).expect("map");
    assert!(map.contains("- [D-2](d-2-deep.md) done — Deep"), "{map}");
    let letter = fs::read_to_string(root.join("records/tasks/d/README.md")).expect("map");
    assert!(
        letter.contains("- [0-999/](0-999/README.md) — 1 tasks"),
        "{letter}"
    );
}

#[test]
fn a_question_is_filed_by_range_with_its_answer_in_a_month_page() {
    let dir = records();
    let root = dir.path();
    asked(root, "Which?");
    let made = run(root, &["request"], Some("blue\n"));
    let request = written(&text(&made.stdout));
    let date = request.rsplit('/').next().expect("n")[..10].to_owned();
    let name = format!("R-{}-1", date.replace('-', ""));
    let name = name.as_str();
    ok(root, &["answer", "Q-1", name, "Blue", "D-1"]);
    let readme = fs::read_to_string(root.join("records/questions/README.md")).expect("readme");
    assert!(readme.contains("— 1 answered"), "{readme}");
    assert!(readme.contains("- [0-999/](0-999/README.md)"), "{readme}");
    let map = fs::read_to_string(root.join("records/questions/0-999/README.md")).expect("map");
    assert!(
        map.contains("- [0-99/](0-99/README.md) — 1 questions"),
        "{map}"
    );
}

#[test]
fn a_file_outside_its_id_folder_fails_s3_unless_flat_is_allowed() {
    let dir = records();
    let root = dir.path();
    write(
        root,
        "records/tasks/d/0-999/100-199/d-5-wrong.md",
        &task_text("D-5", "M1"),
    );
    set_flat(root, true);
    let out = check(root);
    assert!(
        out.contains(
            "d-5-wrong.md  S-3  filed by its ID: it belongs in records/tasks/d/0-999/0-99/"
        ),
        "{out}"
    );
    assert!(!out.contains("d-1-first.md  S-3"), "{out}");
    assert!(!out.contains("d-1-first.md  S-3"), "{out}");
    set_flat(root, false);
    assert!(check(root).contains("d-1-first.md  S-3  filed by its ID"));
}

#[test]
fn the_letter_is_checked_only_on_a_task_file_new_since_the_fork_point() {
    let dir = records();
    let root = dir.path();
    write(
        root,
        "records/tasks/d/0-999/0-99/d-7-old.md",
        &task_text("D-7", "M2"),
    );
    commit(root);
    assert!(!check(root).contains("S-5  M2's task IDs start"));
    git(root, &["checkout", "-q", "-b", "feature/d-1-x"]);
    write(
        root,
        "records/tasks/d/0-999/0-99/d-8-new.md",
        &task_text("D-8", "M2"),
    );
    git(root, &["add", "-A"]);
    let out = check(root);
    assert!(
        out.contains("d-8-new.md  S-5  M2's task IDs start B-"),
        "{out}"
    );
    assert!(!out.contains("d-7-old.md  S-5"), "{out}");
}

#[test]
fn a_folder_over_the_limit_fails_s16_naming_the_cut() {
    let dir = records();
    let root = dir.path();
    let settings = fs::read_to_string(root.join("docs/conventions/settings.yaml")).expect("s");
    write(
        root,
        "docs/conventions/settings.yaml",
        &settings.replace("maxEntries: 200", "maxEntries: 3"),
    );
    for n in 0..4 {
        write(root, &format!("docs/big/f{n}.md"), "# f\n");
    }
    let out = check(root);
    assert!(
        out.contains("docs/big  S-16  4 entries, over the limit of 3; split it into subfolders"),
        "{out}"
    );
}

#[test]
fn a_long_milestone_list_splits_into_pages_and_comes_back_when_it_shrinks() {
    let dir = records();
    let root = dir.path();
    let settings = fs::read_to_string(root.join("docs/conventions/settings.yaml")).expect("s");
    write(
        root,
        "docs/conventions/settings.yaml",
        &settings.replace("pageLines: 150", "pageLines: 20"),
    );
    for n in 2..40 {
        let path = format!("records/tasks/d/0-999/0-99/d-{n}-t{n}.md");
        write(root, &path, &task_text(&format!("D-{n}"), "M1"));
    }
    repo(root, &["lists"]);
    let list = fs::read_to_string(root.join("records/tasks/m1-design.md")).expect("list");
    assert!(
        list.contains("(m1-design-list-1.md)") || list.contains("m1-design-"),
        "{list}"
    );
    assert!(list.lines().count() <= 20, "{list}");
    let page = root.join("records/tasks/m1-design-d-1.md");
    assert!(page.exists() || root.join("records/tasks/m1-design-list-1.md").exists());
    commit(root);
    let out = check(root);
    assert!(
        !out.lines()
            .any(|l| l.contains("records/tasks/m1-design") && l.contains("S-")),
        "{out}"
    );
    write(root, "docs/conventions/settings.yaml", &settings);
    repo(root, &["lists"]);
    let names: Vec<_> = fs::read_dir(root.join("records/tasks"))
        .expect("dir")
        .flatten()
        .map(|e| e.file_name().into_string().expect("n"))
        .collect();
    assert!(
        !names.iter().any(|n| n.starts_with("m1-design-")),
        "{names:?}"
    );
}

fn flat_repo() -> tempfile::TempDir {
    let dir = records();
    let root = dir.path();
    set_flat(root, true);
    write(
        root,
        "docs/guide.md",
        "# G\n\nSee [d](../records/tasks/d-1-first.md).\n",
    );
    let closed =
        task_text("D-3", "M1").replace("state: \"open\"", "state: \"done\"\ndone: \"2026-11-30\"");
    write(root, "records/tasks/d-3-closed.md", &closed);
    let question = "---\nid: \"Q-9\"\ntitle: \"Flat\"\nstate: \"open\"\nasked: \"2026-11-30\"\n---\n# Q-9 — Flat\n\n## Now\n\nn\n\n## Choices\n\nc\n\n## Recommendation\n\nr\n";
    write(root, "records/questions/q-9-flat.md", question);
    commit(root);
    dir
}

#[test]
fn file_by_id_dry_run_names_each_move_and_changes_nothing() {
    let dir = flat_repo();
    let root = dir.path();
    let dry = ok(root, &["file-by-id", "--dry-run"]);
    for want in [
        "records/tasks/d-1-first.md -> records/tasks/d/0-999/0-99/d-1-first.md",
        "records/tasks/done.md -> records/tasks/done/README.md",
        "records/questions/q-9-flat.md -> records/questions/0-999/0-99/q-9-flat.md",
    ] {
        assert!(dry.contains(want), "{dry}");
    }
    assert!(root.join("records/tasks/d-1-first.md").exists());
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn file_by_id_moves_flat_records_rewrites_links_and_leaves_a_passing_check() {
    let dir = flat_repo();
    let root = dir.path();
    ok(root, &["file-by-id"]);
    assert!(
        root.join("records/tasks/d/0-999/0-99/d-1-first.md")
            .exists()
    );
    assert!(root.join("records/tasks/done/README.md").exists());
    let guide = fs::read_to_string(root.join("docs/guide.md")).expect("guide");
    assert!(
        guide.contains("(../records/tasks/d/0-999/0-99/d-1-first.md)"),
        "{guide}"
    );
    let after = fs::read_to_string(root.join("docs/conventions/settings.yaml")).expect("s");
    assert!(!after.contains("flat:"), "{after}");
    assert!(!ok(root, &["file-by-id", "--dry-run"]).contains("->"));
    git(root, &["commit", "-q", "-m", "moved"]);
    let out = check(root);
    let ours = |l: &&str| l.contains("records/tasks/") || l.contains("records/questions/");
    assert!(!out.lines().any(|l| ours(&l)), "{out}");
}

#[test]
fn an_answer_with_a_link_is_rebased_into_the_month_page() {
    let dir = records();
    let root = dir.path();
    write(root, "docs/guide.md", "# G\n");
    commit(root);
    asked(root, "Linked?");
    let made = run(root, &["request"], Some("yes\n"));
    let request = written(&text(&made.stdout));
    let date = request.rsplit('/').next().expect("n")[..10].to_owned();
    let name = format!("R-{}-1", date.replace('-', ""));
    let name = name.as_str();
    ok(
        root,
        &[
            "answer",
            "Q-1",
            name,
            "See [g](../../../../docs/guide.md)",
            "[t](../../../tasks/README.md)",
        ],
    );
    let page =
        fs::read_to_string(root.join(format!("records/questions/answered-{}.md", &date[..7])))
            .or_else(|_| {
                let all = crate::support::files_in(&root.join("records/questions"));
                let p = all
                    .iter()
                    .find(|p| p.to_string_lossy().contains("answered-"))
                    .expect("page");
                fs::read_to_string(p)
            })
            .expect("page");
    assert!(page.contains("[g](../../docs/guide.md)"), "{page}");
    assert!(page.contains("[t](../tasks/README.md)"), "{page}");
}

#[test]
fn a_hand_made_sibling_stays_and_an_emptied_day_page_goes() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Soon"]);
    ok(root, &["done", "D-2", "r"]);
    let day = crate::support::files_in(&root.join("records/tasks/done"));
    assert!(day.iter().any(|p| p.to_string_lossy().ends_with(".md")));
    write(
        root,
        "records/tasks/m1-design-notes.md",
        "# Mine\n\nHand made.\n",
    );
    let path = root.join("records/tasks/d/0-999/0-99/d-2-soon.md");
    let text = fs::read_to_string(&path).expect("t");
    let year = text
        .split("done: \"")
        .nth(1)
        .map(|d| d[..4].to_owned())
        .expect("year");
    fs::write(
        &path,
        text.replace("state: \"done\"", "state: \"open\"")
            .replace("done: \"", "x: \""),
    )
    .expect("w");
    commit(root);
    repo(root, &["lists"]);
    assert!(root.join("records/tasks/m1-design-notes.md").exists());
    assert!(!root.join(format!("records/tasks/done/{year}")).exists());
}

#[test]
fn an_open_questions_links_are_rebased_into_the_readme_and_a_link_above_the_root_fails_s6() {
    let dir = records();
    let root = dir.path();
    write(root, "docs/guide.md", "# G\n");
    commit(root);
    asked(root, "Open one");
    let path = root.join("records/questions/0-999/0-99/q-1-open-one.md");
    let text = fs::read_to_string(&path).expect("q");
    let linked = text.replacen(
        "## Now\n\n",
        "## Now\n\nSee [g](../../../../docs/guide.md) and [up](../../../../../../x.md).\n",
        1,
    );
    fs::write(
        &path,
        linked.replace("## Recommendation\n\n", "## Recommendation\n\nr\n"),
    )
    .expect("w");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "edit"]);
    repo(root, &["lists"]);
    let readme = fs::read_to_string(root.join("records/questions/README.md")).expect("r");
    assert!(readme.contains("[g](../../docs/guide.md)"), "{readme}");
    write(root, "../x.md", "# outside\n");
    let out = check(root);
    assert!(
        out.lines()
            .any(|l| l.contains("q-1-open-one.md") && l.contains("S-6")),
        "{out}"
    );
}
