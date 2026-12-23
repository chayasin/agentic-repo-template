mod common;

use common::{repo, tree, write};
use std::path::Path;

fn out(root: &Path) -> (bool, String) {
    repo(root, &["check"])
}

#[test]
fn s3_fails_a_bad_name_anywhere_in_a_records_folder() {
    let dir = tree();
    let root = dir.path();
    write(root, "records/tasks/2026/12/Design-999-x.md", "# T\n");
    write(root, "records/requests/2026/12/Bad_Name.md", "# R\n");
    let (ok, text) = out(root);
    assert!(!ok, "{text}");
    for want in [
        "records/tasks/2026/12/Design-999-x.md  S-3  a name that breaks",
        "records/requests/2026/12/Bad_Name.md  S-3  a name that breaks",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

fn adr(root: &Path, name: &str, text: &str) {
    write(
        root,
        "docs/adr/README.md",
        &format!("# ADRs\n\n- [{name}]({name})\n"),
    );
    write(root, &format!("docs/adr/{name}"), text);
}

#[test]
fn s5_fails_an_adr_whose_status_its_kind_does_not_allow() {
    let dir = tree();
    let root = dir.path();
    adr(
        root,
        "0001-one.md",
        "---\nid: ADR-0001\nstatus: proposed\n---\n# ADR-0001 — One\n\n- **Status:** maybe\n",
    );
    let (ok, text) = out(root);
    assert!(!ok, "{text}");
    assert!(
        text.contains("docs/adr/0001-one.md  S-5  status \"maybe\" is not one its kind allows"),
        "{text}"
    );
}

#[test]
fn s5_fails_an_adr_with_no_title_and_one_with_no_status() {
    let dir = tree();
    let root = dir.path();
    adr(root, "0001-one.md", "---\nid: ADR-0001\n---\nNo title.\n");
    let (ok, text) = out(root);
    assert!(!ok, "{text}");
    assert!(
        text.contains("docs/adr/0001-one.md:1  S-5  does not open with its title"),
        "{text}"
    );
    adr(
        root,
        "0001-one.md",
        "---\nid: ADR-0001\n---\n# ADR-0001 — One\n",
    );
    let (ok, text) = out(root);
    assert!(!ok, "{text}");
    assert!(
        text.contains("docs/adr/0001-one.md  S-5  no status line"),
        "{text}"
    );
}
