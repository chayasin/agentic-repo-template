mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

const ROLE: &str = "---\nname: builder\ndescription: Builds.\nmodel: sonnet\nreads: [docs/guide.md]\n---\n# builder\n\n- Build it.\n";

fn with_schemas() -> tempfile::TempDir {
    let dir = tree();
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let from = Path::new(&manifest).join("contracts");
    for entry in fs::read_dir(&from).expect("contracts").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") && !name.ends_with(".example.json") {
            let text = fs::read_to_string(entry.path()).expect("schema");
            write(dir.path(), &format!("tools/repo/contracts/{name}"), &text);
        }
    }
    write(dir.path(), "justfile", "check *part:\n    @true\n");
    write(dir.path(), "docs/roles/builder.md", ROLE);
    dir
}

fn problems(root: &Path, check: &str) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    let tag = format!("  {check}  ");
    out.lines()
        .filter(|l| l.contains(&tag))
        .map(str::to_owned)
        .collect()
}

fn has(found: &[String], want: &str) {
    assert!(found.iter().any(|l| l.contains(want)), "{want}\n{found:#?}");
}

#[test]
fn a_role_file_is_judged_by_its_schema_its_models_reads_areas_and_body() {
    let dir = with_schemas();
    let r = dir.path();
    assert_eq!(problems(r, "S-19"), Vec::<String>::new());
    let settings = r.join("docs/conventions/settings.yaml");
    let mut text = fs::read_to_string(&settings).expect("settings");
    text.push_str("\nmodels:\n  description: The models.\n  names: [haiku, opus]\n");
    fs::write(&settings, text).expect("write");
    let bad = "---\nname: judge\ndescription: Judges.\nmodel: sonnet\ngroup: x\nreads: [docs/gone.md]\nareas: [billing]\n---\n# judge\n\nA paragraph.\n";
    write(r, "docs/roles/judge.md", bad);
    let found = problems(r, "S-19");
    has(
        &found,
        "judge.md:1  S-19  role file: repo-role.json refuses the header",
    );
    has(
        &found,
        "role file: the model sonnet is neither inherit nor in models",
    );
    has(&found, "role file: the read docs/gone.md does not exist");
    has(&found, "role file: the area billing has no area file");
    has(
        &found,
        "judge.md:11  S-19  role file: the body holds brief lines only",
    );
}

#[test]
fn a_kind_file_and_a_poc_card_are_judged_by_their_schemas() {
    let dir = with_schemas();
    let r = dir.path();
    let kind = "---\nname: feat\ndescription: A kind.\nletter: F\nsteps:\n  - { role: builder, gate: just check }\n---\n# feat\n";
    write(r, "docs/workflow/kinds/feat.md", kind);
    write(
        r,
        "poc/poc-1-a/README.md",
        "---\ntask: poc-1\nstate: running\nappetite: 0\nexpires: 2026-12-22\nmeasure: Finds 8 of 10\n---\n# poc-1 — A\n",
    );
    write(r, "poc/poc-2-b/README.md", "# poc-2 — B\n");
    has(
        &problems(r, "S-20"),
        "feat.md:1  S-20  kind file: repo-kind.json refuses the header",
    );
    let cards = problems(r, "S-24");
    has(
        &cards,
        "poc/poc-1-a/README.md:1  S-24  POC card: repo-poc.json refuses the header: /appetite",
    );
    has(
        &cards,
        "poc/poc-2-b/README.md:1  S-24  POC card: no header between --- lines",
    );
}

fn area(name: &str, rest: &str) -> String {
    format!("---\nname: {name}\ndescription: An area.\n{rest}---\n# {name}\n")
}

#[test]
fn area_files_hold_one_owner_per_path_real_parents_and_docs() {
    let dir = with_schemas();
    let r = dir.path();
    write(
        r,
        "docs/areas/billing.md",
        &area(
            "billing",
            "owner: alice\nstatus: active\npaths: [tools/]\ndocs: [docs/guide.md]\naliases: [invoicing]\n",
        ),
    );
    assert_eq!(problems(r, "S-21"), Vec::<String>::new());
    write(
        r,
        "docs/areas/web.md",
        &area(
            "site",
            "status: active\npaths: [tools/, docs/]\nexclude: [records/]\ndocs: [docs/gone.md]\naliases: [invoicing]\nparent: shop\n",
        ),
    );
    for (name, parent) in [("a", "b"), ("b", "a")] {
        let rest = format!("owner: x\nstatus: active\nparent: {parent}\n");
        write(r, &format!("docs/areas/{name}.md"), &area(name, &rest));
    }
    let found = problems(r, "S-21");
    for want in [
        "web.md:1  S-21  area file: repo-area.json refuses the header",
        "web.md:1  S-21  area file: the name site is not the file's name",
        "area file: the exclude records/ is under none of its paths",
        "area file: the doc docs/gone.md does not exist",
        "area file: the parent shop is no area",
        "area file: the name invoicing is used twice across areas",
        "area file: the prefix tools/ is also billing's",
        "a.md:1  S-21  area file: a sits in a cycle of parents",
    ] {
        has(&found, want);
    }
}

#[test]
fn a_lesson_tag_parses_names_real_evidence_and_is_on_one_line() {
    let dir = with_schemas();
    let r = dir.path();
    write(r, "records/tasks/README.md", "# T\n");
    write(
        r,
        "records/tasks/2026/12/design-50-x.md",
        "---\nid: \"design-50\"\nkind: \"design\"\nmilestone: M1\nstate: open\ntitle: X\nopened: \"2026-12-01\"\n---\n# design-50 — X\n",
    );
    write(
        r,
        "records/requests/2026/12/2026-12-18-0-day.md",
        "---\ndate: \"2026-12-18\"\norder: 0\nmessages: 1\n---\n## msg-20261218-1 · 00:07\n\n```\nyes\n```\n",
    );
    let good = "- Read no clock. (lesson-1; why: D-50, msg-20261218-1; look again: 2027-03-31)\n";
    write(r, "docs/roles/builder.md", &format!("{ROLE}{good}"));
    assert_eq!(problems(r, "S-22"), Vec::<String>::new());
    let more = "- Again. (lesson-1; why: design-77; look again: 2027-03-31)\n- Bad. (lesson-2; why: D-50)\n- Old. (lesson-03; why: D-50; look again: 2027-03-31)\n";
    write(r, "docs/roles/builder.md", &format!("{ROLE}{good}{more}"));
    write(
        r,
        "docs/workflow/kinds/feat.md",
        "---\nname: feat\ndescription: A kind.\nsteps:\n  - { role: builder, gate: just check }\n---\n# feat\n\nSee (lesson-4; why: D-50; look again: 2027-03-31).\n",
    );
    let found = problems(r, "S-22");
    has(
        &found,
        "builder.md:11  S-22  lesson-1 is also at docs/roles/builder.md:10",
    );
    has(&found, "builder.md:11  S-22  why names design-77");
    has(&found, "builder.md:12  S-22  the tag is not (lesson-<n>;");
    has(&found, "builder.md:13  S-22  repo-lesson.json refuses it");
    has(
        &found,
        "feat.md:9  S-22  a lesson tag sits only on a brief line",
    );
}
