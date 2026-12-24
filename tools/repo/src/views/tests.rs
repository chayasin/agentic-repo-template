use super::CONTRACTS;
use crate::build::build;
use crate::contracts::cases;
use crate::ids::Ids;
use crate::kinds::Kinds;
use crate::settings::Settings;
use rusqlite::Connection;
use rusqlite::types::ValueRef;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    Path::new(&manifest).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path)).expect(path)
}

fn example(schema: &str, case: Option<&str>) -> Option<String> {
    let dir = repo_root().join(crate::contracts::TOOL);
    let published = !std::fs::read_dir(&dir).expect("contracts").any(|e| {
        e.expect("entry")
            .file_name()
            .to_string_lossy()
            .ends_with(".example.json")
    });
    if published {
        return None;
    }
    let text = std::fs::read_to_string(dir.join(format!("{schema}.example.json"))).expect(schema);
    let mut value = serde_json::from_str(&text).expect(schema);
    if let Some(name) = case {
        let text = std::fs::read_to_string(dir.join(format!("{schema}.cases.tsv"))).expect(schema);
        let found = cases::parse(&text).expect(schema);
        let case = found.iter().find(|c| c.name == name).expect(name);
        value = cases::apply(&value, case).expect(name);
    }
    Some(serde_json::to_string_pretty(&value).expect("json"))
}

fn put(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    std::fs::write(full, text).expect("write");
}

fn headed(schema: &str, case: Option<&str>, body: &str) -> Option<String> {
    Some(format!("---\n{}\n---\n{body}", example(schema, case)?))
}

const HEADERS: [(&str, &str, Option<&str>); 7] = [
    ("docs/roles/builder.md", "repo-role", None),
    (
        "docs/roles/coordinator.md",
        "repo-role",
        Some("coordinator"),
    ),
    ("docs/roles/reviewer.md", "repo-role", Some("reviewer")),
    ("docs/workflow/kinds/feat.md", "repo-kind", None),
    ("docs/workflow/kinds/poc.md", "repo-kind", Some("poc")),
    ("docs/areas/billing.md", "repo-area", None),
    ("docs/areas/security.md", "repo-area", Some("security")),
];

fn seed(root: &Path) -> Option<()> {
    for (file, schema, case) in HEADERS {
        put(root, file, &headed(schema, case, "# h\n")?);
    }
    put(root, "docs/roles/README.md", "# Roles\n");
    put(root, "packages/billing/plan.ts", "export const plan = 1;\n");
    put(
        root,
        "packages/billing/legacy/old.ts",
        "export const old = 1;\n",
    );
    let body = "# feat-71 — An export button on the report\n\n## Brief\n\nWhy.\n\n## Steps\n\n- [x] one\n- [ ] two\n";
    put(
        root,
        "records/tasks/2026/12/feat-71-an-export-button.md",
        &headed("repo-task", None, body)?,
    );
    put(
        root,
        "docs/conventions/settings.yaml",
        &example("repo-settings", None)?,
    );
    Some(())
}

fn indexed() -> Option<(tempfile::TempDir, Connection)> {
    let dir = tempfile::tempdir().expect("tempdir");
    seed(dir.path())?;
    let settings = Settings::parse(&read("docs/conventions/settings.yaml")).expect("settings");
    let kinds = Kinds::new(&settings);
    let tree = crate::walk::walk(dir.path(), &[]);
    let mut db = crate::store::open(":memory:").expect("open");
    build(&mut db, dir.path(), &tree, (&kinds, &Ids::standard())).expect("build");
    Some((dir, db))
}

fn cell(v: ValueRef) -> String {
    match v {
        ValueRef::Null => "NULL".into(),
        ValueRef::Integer(n) => n.to_string(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
        other => format!("{other:?}"),
    }
}

fn rows(db: &Connection, sql: &str) -> Vec<String> {
    let mut statement = db.prepare(sql).expect(sql);
    let width = statement.column_count();
    let mut found = Vec::new();
    let mut all = statement.query([]).expect("query");
    while let Some(row) = all.next().expect("row") {
        let cells: Vec<String> = (0..width)
            .map(|i| cell(row.get_ref(i).expect("cell")))
            .collect();
        found.push(cells.join("|"));
    }
    found
}

#[test]
fn the_views_are_the_contracts_word_for_word() {
    for (doc, sql) in CONTRACTS {
        let text = read(doc);
        let block = text
            .split("```sql\n")
            .nth(1)
            .and_then(|b| b.split("```").next());
        assert_eq!(block, Some(sql), "{doc}");
    }
}

#[test]
fn role_files_give_the_role_views() {
    let Some((_dir, db)) = indexed() else {
        return;
    };
    let roles = rows(&db, "SELECT name, model FROM roles ORDER BY name");
    assert_eq!(
        roles,
        ["builder|sonnet", "coordinator|inherit", "reviewer|opus"]
    );
    let tools = rows(
        &db,
        "SELECT tool FROM role_tools WHERE role = 'builder' ORDER BY idx",
    );
    assert_eq!(tools, ["Read", "Edit", "Write", "Bash", "Grep", "Glob"]);
    let when = "SELECT condition, idx, path FROM role_reads WHERE role = 'reviewer' AND condition IS NOT NULL ORDER BY condition";
    assert_eq!(
        rows(&db, when),
        [
            "a hard rule is touched|0|docs/principles.md",
            "the diff crosses a contract|0|docs/contracts/"
        ]
    );
    let plain = "SELECT count(*) FROM role_reads WHERE role = 'builder' AND condition IS NULL";
    assert_eq!(rows(&db, plain), ["4"]);
    assert!(rows(&db, "SELECT * FROM role_areas").is_empty());
    assert_eq!(
        rows(
            &db,
            "SELECT kind FROM files WHERE path = 'docs/roles/README.md'"
        ),
        ["map"]
    );
}

#[test]
fn kind_files_give_steps_in_order_and_the_branch_default() {
    let Some((_dir, db)) = indexed() else {
        return;
    };
    let kinds = rows(&db, "SELECT name, branch_type FROM kinds ORDER BY name");
    assert_eq!(kinds, ["feat|feature", "poc|poc"]);
    let steps = rows(
        &db,
        "SELECT idx, role, gate FROM kind_steps WHERE kind = 'feat' ORDER BY idx",
    );
    assert_eq!(
        steps,
        [
            "0|builder|just check",
            "1|reviewer|just review",
            "2|coordinator|just land"
        ]
    );
    assert_eq!(
        rows(&db, "SELECT section FROM kind_sections WHERE kind = 'poc'"),
        ["Question"]
    );
}

#[test]
fn area_files_place_a_file_and_leave_out_the_excluded() {
    let Some((_dir, db)) = indexed() else {
        return;
    };
    let areas = rows(&db, "SELECT name, owner, status FROM areas ORDER BY name");
    assert_eq!(areas, ["billing|alice|active", "security|NULL|orphan"]);
    let paths = rows(
        &db,
        "SELECT prefix, excluded FROM area_paths ORDER BY excluded, idx",
    );
    assert_eq!(
        paths,
        [
            "packages/billing/|0",
            "apps/api/src/billing/|0",
            "packages/billing/legacy/|1"
        ]
    );
    let names = rows(&db, "SELECT name, area FROM area_names ORDER BY name");
    assert_eq!(
        names,
        ["billing|billing", "invoicing|billing", "security|security"]
    );
    let placed = rows(&db, "SELECT path, area FROM file_area ORDER BY path");
    assert_eq!(placed, ["packages/billing/plan.ts|billing"]);
}

#[test]
fn a_task_file_gives_its_row_links_sections_and_steps() {
    let Some((_dir, db)) = indexed() else {
        return;
    };
    let task = rows(
        &db,
        "SELECT id, n, kind, milestone, state, parent, area, opened, started, done FROM tasks",
    );
    assert_eq!(
        task,
        ["feat-71|71|feat|phase-2|claimed|goal-70|billing|2026-12-18|2026-12-19|NULL"]
    );
    let links = rows(
        &db,
        "SELECT field, idx, target FROM task_links ORDER BY field",
    );
    assert_eq!(
        links,
        ["for|0|req-12", "from|0|msg-20261218-40", "from|1|retro-30"]
    );
    assert_eq!(
        rows(&db, "SELECT heading FROM task_sections ORDER BY line"),
        ["Brief", "Steps"]
    );
    assert_eq!(rows(&db, "SELECT done, total FROM task_steps"), ["1|2"]);
}

const PLANNED: [(&str, &str); 15] = [
    (
        "SELECT path FROM places WHERE name = 'roles'",
        "docs/roles/",
    ),
    ("SELECT count(*) FROM places", "14"),
    (
        "SELECT id || ':' || prefix || ':' || COALESCE(due, '-') FROM milestones ORDER BY idx",
        "M1:D:2027-01-31,phase-2:design:-",
    ),
    (
        "SELECT name || '=' || core FROM task_states WHERE name <> core",
        "waiting-uat=blocked",
    ),
    ("SELECT count(*), sum(active) FROM flow_knobs", "24|8"),
    (
        "SELECT value FROM flow_knobs WHERE active AND knob = 'reviewRounds'",
        "2",
    ),
    ("SELECT * FROM adapt", "2|90|20|32768"),
    ("SELECT version, applied FROM template", "0.2.0|2027-01-10"),
    (
        "SELECT name, repo FROM adapt_children",
        "sibling|../sibling",
    ),
    ("SELECT name FROM models ORDER BY idx", "haiku,sonnet,opus"),
    (
        "SELECT setting, count(*) FROM setting_paths GROUP BY setting ORDER BY setting",
        "core|4,ownerGated|7,ownerPaths|1",
    ),
    (
        "SELECT path, field, value FROM owner_gated_fields",
        "docs/adr/|status|accepted",
    ),
    ("SELECT count(*), count(alias) FROM id_words", "11|5"),
    ("SELECT word FROM id_words WHERE alias = 'RQ'", "req"),
    (
        "SELECT profile, path, rule FROM check_profiles ORDER BY rule",
        "poc|poc/|S-17,poc|poc/|S-4",
    ),
];

#[test]
fn the_planned_settings_fill_every_settings_view() {
    let Some((_dir, db)) = indexed() else {
        return;
    };
    for (sql, want) in PLANNED {
        assert_eq!(rows(&db, sql).join(","), want, "{sql}");
    }
}

#[test]
fn a_broken_header_or_settings_file_gives_no_rows() {
    let dir = tempfile::tempdir().expect("tempdir");
    put(
        dir.path(),
        "docs/roles/broken.md",
        "---\nname: [unclosed\n---\n# b\n",
    );
    put(
        dir.path(),
        "docs/conventions/settings.yaml",
        "places: [unclosed\n",
    );
    let settings = Settings::parse(&read("docs/conventions/settings.yaml")).expect("settings");
    let tree = crate::walk::walk(dir.path(), &[]);
    let mut db = crate::store::open(":memory:").expect("open");
    build(
        &mut db,
        dir.path(),
        &tree,
        (&Kinds::new(&settings), &Ids::standard()),
    )
    .expect("build");
    assert_eq!(
        rows(&db, "SELECT kind FROM files ORDER BY kind"),
        ["role", "settings"]
    );
    assert!(rows(&db, "SELECT * FROM roles").is_empty());
    assert!(rows(&db, "SELECT * FROM settings").is_empty());
    assert_eq!(rows(&db, "SELECT * FROM adapt"), ["2|NULL|NULL|NULL"]);
}
