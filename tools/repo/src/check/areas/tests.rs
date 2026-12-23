use super::check;
use crate::check::Repo;
use crate::ids::Ids;
use crate::kinds::Kinds;
use crate::settings::Settings;
use rusqlite::Connection;
use std::path::Path;

const AREA: &str = "---\nname: billing\ndescription: Invoices.\nowner: alice\nstatus: active\npaths: [packages/billing/]\ndocs: [docs/billing.md]\naliases: [invoicing]\n---\n# billing\n";

const BASE: [(&str, &str); 6] = [
    ("docs/areas/billing.md", AREA),
    ("docs/billing.md", "# Billing\n"),
    (
        "packages/billing/AGENTS.md",
        "# AGENTS.md — billing\n\n- Cents, never float.\n",
    ),
    ("packages/billing/CLAUDE.md", "@AGENTS.md\n"),
    ("packages/billing/plan.ts", "export const plan = 1;\n"),
    ("tools/x/run.rs", "fn main() {}\n"),
];

fn settings() -> Settings {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let path = Path::new(&manifest).join("../../docs/conventions/settings.yaml");
    Settings::parse(&std::fs::read_to_string(path).expect("settings")).expect("settings")
}

fn build(files: &[(&str, &str)]) -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().expect("tempdir");
    for (path, text) in files {
        let full = dir.path().join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, text).expect("write");
    }
    let tree = crate::walk::walk(dir.path(), &[]);
    let mut db = crate::store::open(":memory:").expect("open");
    let kinds = Kinds::new(&settings());
    crate::build::build(&mut db, dir.path(), &tree, (&kinds, &Ids::standard())).expect("build");
    (dir, db)
}

pub fn indexed(extra: &[(&str, &str)]) -> (tempfile::TempDir, Connection) {
    let mut all = BASE.to_vec();
    all.extend_from_slice(extra);
    build(&all)
}

fn found(dir: &Path, db: &Connection) -> Vec<String> {
    let settings = settings();
    let tree = crate::walk::walk(dir, &[]);
    let repo = Repo::new(db, &settings, &tree, dir);
    check(&repo)
        .expect("check")
        .into_iter()
        .map(|p| format!("{}:{} {}", p.path, p.line, p.check))
        .collect()
}

#[test]
fn a_placed_folder_with_its_pair_passes_and_code_outside_warns_by_folder() {
    let (dir, db) = indexed(&[(
        "records/tasks/2026/12/feat-7-a.md",
        "---\nid: feat-7\narea: invoicing\n---\n# feat-7 — A\n",
    )]);
    assert_eq!(found(dir.path(), &db), ["tools/x/:0 S-21 warn"]);
}

#[test]
fn with_no_area_code_never_warns() {
    let (dir, db) = build(&BASE[4..]);
    assert!(found(dir.path(), &db).is_empty());
}

#[test]
fn the_tool_s_own_code_in_no_area_never_warns() {
    let (dir, db) = indexed(&[
        ("tools/repo/src/main.rs", "fn main() {}\n"),
        ("packages/x/run.ts", "export const x = 1;\n"),
    ]);
    assert_eq!(
        found(dir.path(), &db),
        ["packages/x/:0 S-21 warn", "tools/x/:0 S-21 warn"]
    );
}

#[test]
fn an_area_may_claim_the_tool_s_own_folder() {
    let tool = "---\nname: tool\ndescription: The tool.\nowner: alice\nstatus: active\npaths: [tools/repo/]\n---\n# tool\n";
    let (dir, db) = indexed(&[
        ("docs/areas/tool.md", tool),
        ("tools/repo/src/main.rs", "fn main() {}\n"),
        ("tools/repo/src/AGENTS.md", "# AGENTS.md — tool\n\n- One.\n"),
        ("tools/repo/src/CLAUDE.md", "@AGENTS.md\n"),
    ]);
    assert_eq!(found(dir.path(), &db), ["tools/x/:0 S-21 warn"]);
}

#[test]
fn an_unknown_area_a_broken_pair_and_a_stray_file_fail() {
    let (dir, db) = indexed(&[
        (
            "docs/adr/2026/12/adr-3-a.md",
            "---\nid: adr-3\nstatus: proposed\narea: shipping\n---\n# adr-3 — A\n",
        ),
        (
            "packages/billing/api/AGENTS.md",
            "# AGENTS.md — shipping\n\n- One.\n",
        ),
        ("packages/billing/api/CLAUDE.md", "@AGENTS.md\nRun tests.\n"),
        (
            "packages/billing/db/AGENTS.md",
            "# AGENTS.md — billing\n\nA paragraph.\n",
        ),
        ("packages/billing/db/CLAUDE.md", "@AGENTS.md\n"),
        ("apps/web/CLAUDE.md", "@AGENTS.md\n"),
        ("apps/web/AGENTS.md.bak", ""),
        (
            "records/sessions/2026/12/AGENTS.md",
            "# AGENTS.md — billing\n",
        ),
    ]);
    let mut got = found(dir.path(), &db);
    got.sort();
    assert_eq!(
        got,
        [
            "apps/web/CLAUDE.md:0 S-23",
            "docs/adr/2026/12/adr-3-a.md:0 S-5",
            "packages/billing/api/AGENTS.md:0 S-23",
            "packages/billing/api/AGENTS.md:1 S-23",
            "packages/billing/db/AGENTS.md:3 S-23",
            "records/sessions/2026/12/AGENTS.md:0 S-23",
            "records/sessions/2026/12/AGENTS.md:1 S-23",
            "tools/x/:0 S-21 warn",
        ]
    );
}
