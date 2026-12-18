use crate::support::{git_in, repo};

fn started(r: &crate::support::Repo, id: &str) -> std::path::PathBuf {
    r.repo(&r.root, &["start", id]).expect("start");
    r.dir
        .path()
        .join(format!("repo.worktrees/{}", id.to_lowercase()))
}

#[test]
fn land_refuses_when_main_moved_after_the_check_and_leaves_everything_as_it_was() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    let root = r.root.to_string_lossy().into_owned();
    let branch = git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]);
    r.approve("D-1");
    let err = r
        .with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &root)])
        .expect_err("moved");
    assert!(err.contains("land it again"), "{err}");
    assert_eq!(r.subjects("main")[0], "moved");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
    assert_eq!(
        git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]),
        branch
    );
}

#[test]
fn land_refuses_a_branch_that_does_not_rebase_and_changes_nothing() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.commit_in(&r.root, "src/app.ts", "export const app = 3;\n");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    let branch = git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]);
    r.approve("D-1");
    let err = r
        .repo(&r.root, &["land", "D-1", "x"])
        .expect_err("conflict");
    assert!(err.contains("does not rebase cleanly"), "{err}");
    assert!(
        err.trim_end()
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("not landed: ")),
        "{err}"
    );
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    assert_eq!(
        git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]),
        branch
    );
    assert_eq!(git_in(&tree, &["status", "--porcelain"]), "");
    assert!(tree.exists());
}

#[test]
fn a_hotfix_that_conflicts_on_main_leaves_main_unchanged_and_says_what_to_do() {
    let r = repo();
    git_in(&r.root, &["tag", "-a", "v1.0.0", "-m", "v1.0.0"]);
    r.commit_in(&r.root, "src/app.ts", "export const app = 2;\n");
    r.repo(&r.root, &["hotfix", "D-2", "1.0"]).expect("hotfix");
    let tree = r.dir.path().join("repo.worktrees/d-2");
    r.commit_in(&tree, "src/app.ts", "export const app = 5;\n");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    r.approve("D-2");
    let err = r.repo(&r.root, &["land", "D-2", "x"]).expect_err("pick");
    assert!(err.contains("main is unchanged"), "{err}");
    assert!(err.contains("git cherry-pick -x"), "{err}");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(r.subjects("release/1.0")[0], "D-2 Fix the crash");
}

#[test]
fn a_retry_after_lands_own_rebase_needs_no_new_review() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.commit_in(&r.root, "src/other.ts", "export const other = 1;\n");
    r.approve("D-1");
    let root = r.root.to_string_lossy().into_owned();
    r.with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &root)])
        .expect_err("moved");
    r.repo(&r.root, &["land", "D-1", "x"]).expect("retry");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
}

#[test]
fn a_commit_added_during_the_check_is_not_landed_unreviewed() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    let path = tree.to_string_lossy().into_owned();
    let err = r
        .with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &path)])
        .expect_err("unreviewed");
    assert!(err.contains("has no approval"), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

const ADR: &str =
    "---\nid: \"ADR-000N\"\nstatus: \"proposed\"\nsummary: \"S\"\n---\n# ADR-000N — S\n";

fn with_adr(r: &crate::support::Repo, at: &std::path::Path, n: u8) {
    let name = format!("docs/adr/000{n}-s.md");
    let text = ADR.replace('N', &n.to_string());
    crate::support::write(at, &name, &text);
    r.repo(at, &["lists"]).expect("lists");
    r.commit_in(at, &name, &text);
}

#[test]
fn a_conflict_only_in_generated_lists_is_regenerated_and_the_approval_stays() {
    let r = repo();
    let tree = started(&r, "D-1");
    with_adr(&r, &tree, 2);
    with_adr(&r, &r.root, 3);
    r.approve("D-1");
    let out = r.repo(&r.root, &["land", "D-1", "x"]).expect("land");
    assert!(out.contains("landed D-1 as"), "{out}");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    let map = std::fs::read_to_string(r.root.join("docs/adr/README.md")).expect("map");
    assert!(
        map.contains("0002-s.md") && map.contains("0003-s.md"),
        "{map}"
    );
    assert!(!map.contains("<<<<<<<"), "{map}");
}

#[test]
fn a_conflict_in_a_generated_list_and_a_real_file_still_stops() {
    let r = repo();
    let tree = started(&r, "D-1");
    with_adr(&r, &tree, 2);
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    with_adr(&r, &r.root, 3);
    r.commit_in(&r.root, "src/app.ts", "export const app = 3;\n");
    r.approve("D-1");
    let err = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("stop");
    assert!(err.contains("does not rebase cleanly"), "{err}");
    assert_eq!(git_in(&tree, &["status", "--porcelain"]), "");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

fn edit_intro(r: &crate::support::Repo, at: &std::path::Path, words: &str) {
    let path = at.join("docs/adr/README.md");
    let text = std::fs::read_to_string(&path).expect("read");
    let text = text.replacen("# ADRs", &format!("# ADRs\n\n{words}"), 1);
    r.commit_in(at, "docs/adr/README.md", &text);
}

fn last_line(text: &str) -> String {
    text.trim_end().lines().last().unwrap_or("").to_owned()
}

#[test]
fn both_sides_editing_a_generated_lists_intro_stops_and_lands_no_markers() {
    let r = repo();
    let tree = started(&r, "D-1");
    with_adr(&r, &tree, 2);
    edit_intro(&r, &tree, "Branch words.");
    with_adr(&r, &r.root, 3);
    edit_intro(&r, &r.root, "Main words.");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    r.approve("D-1");
    let err = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("stop");
    assert!(last_line(&err).starts_with("not landed: "), "{err}");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    let map = std::fs::read_to_string(r.root.join("docs/adr/README.md")).expect("map");
    assert!(!map.contains("<<<<<<<"), "{map}");
    assert_eq!(git_in(&tree, &["status", "--porcelain"]), "");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn the_approval_is_not_carried_when_the_real_diff_changed_in_a_regenerated_rebase() {
    let r = repo();
    r.commit_in(&r.root, "src/many.ts", "a\nb\nc\nd\ne\nf\ng\n");
    let tree = started(&r, "D-1");
    with_adr(&r, &tree, 2);
    r.commit_in(&tree, "src/many.ts", "A\nb\nc\nd\ne\nf\ng\n");
    with_adr(&r, &r.root, 3);
    r.commit_in(&r.root, "src/many.ts", "a\nb\nC\nd\ne\nf\ng\n");
    r.approve("D-1");
    let err = r
        .repo(&r.root, &["land", "D-1", "x"])
        .expect_err("no carry");
    assert!(err.contains("has no approval"), "{err}");
    assert!(last_line(&err).starts_with("not landed: "), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

fn land_with_main_moved_by(r: &crate::support::Repo, file: &str) -> Result<String, String> {
    let root = r.root.to_string_lossy().into_owned();
    r.with_env(
        &r.root,
        &["land", "D-1", "x"],
        &[("STUB_MOVE", &root), ("STUB_FILE", file)],
    )
}

#[test]
fn a_records_only_commit_on_main_during_the_check_still_lands() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    land_with_main_moved_by(&r, "records/requests/note.md").expect("lands");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    assert!(r.subjects("main").contains(&"moved".to_owned()));
    let shown = git_in(&r.root, &["show", "main:src/app.ts"]);
    assert_eq!(shown.trim(), "export const app = 2;");
}

#[test]
fn a_code_commit_on_main_during_the_check_still_refuses() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    let err = land_with_main_moved_by(&r, "src/other.ts").expect_err("moved");
    assert!(err.contains("land it again"), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn a_records_commit_on_a_path_the_branch_changed_refuses() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "records/requests/note.md", "branch\n");
    r.approve("D-1");
    let err = land_with_main_moved_by(&r, "records/requests/note.md").expect_err("moved");
    assert!(err.contains("land it again"), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}
