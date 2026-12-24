use super::{adr, checked, own, project, read, run};
use crate::common::write;

#[test]
fn a_link_to_a_superseded_adr_warns_and_the_index_keeps_it_on_the_past_page() {
    let dir = project();
    let root = dir.path();
    own(root, 1, "superseded", "superseded_by: \"tadr-2\"\n");
    own(root, 2, "accepted", "amends: [\"tadr-1\"]\n");
    own(root, 3, "rejected", "");
    write(
        root,
        "docs/guide.md",
        "# Guide\n*Status: draft.*\n\n[old](adr/template/tadr-1-t.md)\n",
    );
    run(root, &["lists"]);
    let list = read(root, "docs/adr/template/README.md");
    assert!(
        !list.contains("tadr-1-t.md") && !list.contains("tadr-3-t.md"),
        "{list}"
    );
    let past = read(root, "docs/adr/template/past.md");
    assert!(
        past.contains("(superseded by tadr-2)") && past.contains("(rejected)"),
        "{past}"
    );
    let out = checked(root);
    assert!(out.contains("docs/guide.md:4  S-11"), "{out}");
    assert!(!out.contains("past.md:"), "{out}");
}

const OLD: &str = "docs/adr/template/tadr-1-t.md";

#[test]
fn a_file_under_the_decisions_folder_may_link_a_superseded_adr_and_no_other_file_may() {
    let dir = project();
    let root = dir.path();
    own(root, 1, "superseded", "superseded_by: \"tadr-2\"\n");
    let amends = "amends: [\"tadr-1\"]\n";
    let text = adr("tadr-2", "accepted", amends) + "\n[old](tadr-1-t.md)\n";
    write(root, "docs/adr/template/tadr-2-t.md", &text);
    for path in ["docs/adr-notes.md", "docs/guide.md"] {
        let page = format!("# G\n*Status: draft.*\n\n[old]({})\n", &OLD[5..]);
        write(root, path, &page);
    }
    let out = checked(root);
    assert!(!out.contains("tadr-2-t.md:"), "{out}");
    for path in ["docs/adr-notes.md", "docs/guide.md"] {
        let warned = format!("{path}:4  S-11  links {OLD}, which is superseded");
        assert!(out.contains(&warned), "{warned}\n{out}");
    }
}

#[test]
fn a_file_under_the_decisions_folder_still_warns_on_a_superseded_doc_that_is_no_adr() {
    let dir = project();
    let root = dir.path();
    write(root, "docs/old.md", "# Old\n*Status: superseded.*\n");
    let text = adr("tadr-1", "accepted", "") + "\n[old](../../old.md)\n";
    write(root, OLD, &text);
    let out = checked(root);
    assert!(
        out.contains("links docs/old.md, which is superseded"),
        "{out}"
    );
}
