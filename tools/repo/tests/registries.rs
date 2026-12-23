mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

const ROLE: &str = "---\nname: builder\ndescription: Builds.\nmodel: sonnet\nreadsWhen: { \"a contract changes\": [docs/a.md] }\n---\n# builder\n";

fn kind(name: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: A kind.\nsteps:\n  - {{ role: builder, gate: just check }}\n---\n# {name}\n"
    )
}

fn sql(root: &Path, query: &str) -> String {
    let (ok, out) = repo(root, &["sql", query, "--json"]);
    assert!(ok, "{out}");
    out
}

#[test]
fn role_kind_area_and_settings_files_take_their_kind_from_the_places() {
    let dir = tree();
    let r = dir.path();
    write(r, "docs/roles/builder.md", ROLE);
    write(r, "docs/roles/README.md", "# Roles\n");
    write(r, "docs/workflow/kinds/feat.md", &kind("feat"));
    write(
        r,
        "docs/areas/billing.md",
        "---\nname: billing\n---\n# billing\n",
    );
    let query = "SELECT path, kind FROM files WHERE kind NOT IN ('doc', 'map') ORDER BY path";
    let out = sql(r, query);
    let want = "{\"path\":\"docs/areas/billing.md\",\"kind\":\"area\"}\n{\"path\":\"docs/conventions/settings.yaml\",\"kind\":\"settings\"}\n{\"path\":\"docs/roles/builder.md\",\"kind\":\"role\"}\n{\"path\":\"docs/workflow/kinds/feat.md\",\"kind\":\"task-kind\"}\n";
    assert_eq!(out, want);
    let reads = sql(r, "SELECT role, condition, path FROM role_reads");
    assert_eq!(
        reads,
        "{\"role\":\"builder\",\"condition\":\"a contract changes\",\"path\":\"docs/a.md\"}\n"
    );
    let flow = sql(r, "SELECT count(*) AS n FROM flow_knobs WHERE active");
    assert_eq!(flow, "{\"n\":8}\n");
}

#[test]
fn a_moved_place_reads_its_files_again() {
    let dir = tree();
    let r = dir.path();
    write(r, "docs/roles/builder.md", ROLE);
    write(r, "docs/people/builder.md", ROLE);
    let query = "SELECT path FROM files WHERE kind = 'role'";
    assert_eq!(sql(r, query), "{\"path\":\"docs/roles/builder.md\"}\n");
    let settings = r.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&settings).expect("settings");
    let moved = text.replacen(
        "  status: docs/status.md\n",
        "  status: docs/status.md\n  roles: docs/people/\n",
        1,
    );
    assert_ne!(moved, text);
    fs::write(&settings, moved).expect("write");
    assert_eq!(sql(r, query), "{\"path\":\"docs/people/builder.md\"}\n");
    let roles = sql(r, "SELECT path FROM roles");
    assert_eq!(roles, "{\"path\":\"docs/people/builder.md\"}\n");
}

#[test]
fn a_new_kind_file_links_an_earlier_mention_without_touching_it() {
    let dir = tree();
    let r = dir.path();
    write(r, "docs/workflow/kinds/feat.md", &kind("feat"));
    write(r, "docs/plan.md", "# Plan\n\nSee zap-3 first.\n");
    let query = "SELECT path, line FROM mentions WHERE id = 'zap-3'";
    assert_eq!(sql(r, query), "");
    let before = fs::metadata(r.join("docs/plan.md"))
        .expect("meta")
        .modified()
        .expect("time");
    write(r, "docs/workflow/kinds/zap.md", &kind("zap"));
    assert_eq!(sql(r, query), "{\"path\":\"docs/plan.md\",\"line\":3}\n");
    let after = fs::metadata(r.join("docs/plan.md"))
        .expect("meta")
        .modified()
        .expect("time");
    assert_eq!(before, after);
    let (_, related) = repo(r, &["related", "zap-3"]);
    assert!(related.contains("docs/plan.md:3"), "{related}");
}

#[test]
fn an_unchanged_tree_reads_nothing_again() {
    let dir = tree();
    let r = dir.path();
    write(r, "docs/workflow/kinds/feat.md", &kind("feat"));
    repo(r, &["index"]);
    let (_, out) = repo(r, &["index"]);
    assert!(out.contains(" 0 changed, 0 removed"), "{out}");
}

fn kind_problems(root: &Path) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    out.lines()
        .filter(|l| l.contains("kind file:"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_kind_files_roles_and_gates_must_exist_and_its_name_be_its_files() {
    let dir = tree();
    let r = dir.path();
    write(
        r,
        "justfile",
        "check *part:\n    @true\nreview id:\n    @true\n",
    );
    write(r, "docs/roles/builder.md", ROLE);
    write(r, "docs/workflow/kinds/feat.md", &kind("feat"));
    assert_eq!(kind_problems(r), Vec::<String>::new());
    let bad = "---\nname: fixes\ndescription: A kind.\nsteps:\n  - { role: judge, gate: just land }\n---\n# fix\n";
    write(r, "docs/workflow/kinds/fix.md", bad);
    let found = kind_problems(r).join("\n");
    assert!(
        found.contains("the name fixes is not the file's name"),
        "{found}"
    );
    assert!(
        found.contains("the step's role judge has no role file docs/roles/judge.md"),
        "{found}"
    );
    assert!(
        found.contains("the gate just land is not a justfile recipe"),
        "{found}"
    );
    assert!(
        found.starts_with("docs/workflow/kinds/fix.md:1  S-20"),
        "{found}"
    );
    write(r, "docs/workflow/kinds/fix.md", "# fix\n");
    assert!(kind_problems(r).join("\n").contains("no header"));
}

#[test]
fn a_kind_named_as_a_reserved_word_or_a_milestone_is_refused() {
    let dir = tree();
    let r = dir.path();
    write(r, "justfile", "check *part:\n    @true\n");
    write(r, "docs/roles/builder.md", ROLE);
    let settings = r.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&settings).expect("settings");
    let renamed = text.replacen("{ id: M3,", "{ id: later,", 1);
    assert_ne!(renamed, text);
    fs::write(&settings, renamed).expect("write");
    write(r, "docs/workflow/kinds/feat.md", &kind("feat"));
    assert_eq!(kind_problems(r), Vec::<String>::new());
    write(r, "docs/workflow/kinds/msg.md", &kind("msg"));
    write(r, "docs/workflow/kinds/later.md", &kind("later"));
    let found = kind_problems(r).join("\n");
    assert!(
        found.contains("msg.md:1  S-20  kind file: msg is a reserved word or a milestone's name"),
        "{found}"
    );
    assert!(
        found.contains(
            "later.md:1  S-20  kind file: later is a reserved word or a milestone's name"
        ),
        "{found}"
    );
}
