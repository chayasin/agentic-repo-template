mod common;

use common::{repo, tree, write};

#[test]
fn regroup_is_refused_and_changes_nothing() {
    let dir = tree();
    let root = dir.path();
    write(root, "records/requests/2026/11/2026-11-30-1-a.md", "# R\n");
    let (ok, _) = repo(root, &["regroup"]);
    assert!(!ok);
    assert!(
        root.join("records/requests/2026/11/2026-11-30-1-a.md")
            .exists()
    );
}
