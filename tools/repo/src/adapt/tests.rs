use super::items::{Item, Source};
use super::{land_lines, lesson, verdict};
use rusqlite::Connection;
use serde_json::{Map, Value, json};

fn example(schema: &str) -> Option<Value> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let path = std::path::Path::new(&manifest).join(format!("contracts/{schema}.example.json"));
    let text = std::fs::read_to_string(path).ok()?;
    Some(serde_json::from_str(&text).expect(schema))
}

fn judge() -> crate::contracts::Judge {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let root = std::path::Path::new(&manifest).join("../..");
    crate::contracts::Judge::load(&root, &[lesson::SCHEMA])
}

fn object(rows: &[Item]) -> Value {
    let mut map = Map::new();
    for r in rows {
        let value = r
            .value
            .parse::<i64>()
            .map_or_else(|_| json!(r.value), |n| json!(n));
        let (field, sub) = r.key.split_once('.').unwrap_or((&r.key, ""));
        if r.idx < 0 {
            map.insert(field.to_owned(), value);
            continue;
        }
        let list = map.entry(field).or_insert_with(|| json!([]));
        let items = list.as_array_mut().expect("list");
        let at = usize::try_from(r.idx).expect("idx");
        if sub.is_empty() {
            items.push(value);
            continue;
        }
        if items.len() <= at {
            items.push(json!({}));
        }
        items[at][sub] = value;
    }
    Value::Object(map)
}

#[test]
fn the_verdict_line_reads_and_writes_the_example() {
    let line = "changes task=D-68 round=1 must=3 should=2";
    let found = verdict::parse(line).expect("parse");
    let c = found.counts.clone().expect("counts");
    assert_eq!(verdict::line(&found.verdict, &c), line);
    if let Some(want) = example("repo-verdict") {
        let got = json!({"verdict": found.verdict, "task": c.task, "round": c.round, "must": c.must, "should": c.should});
        assert_eq!(got, want);
    }
}

#[test]
fn a_verdict_line_the_contract_refuses_does_not_parse() {
    let sha = "a".repeat(40);
    for bad in [
        "reject task=D-1 round=1 must=0 should=0",
        "approve round=1 must=0 should=0",
        "approve task=D-1 round=0 must=0 should=0",
        "approve task=D-1 round=1 must=1 should=0",
        "changes task=D-1 round=1 must=0 should=0",
        &format!("changes task=D-1 round=1 must=1 should=0 carried-from={sha}"),
        "approve task=D-1 round=1 must=0 should=0 carried-from=05ec17e",
        "approve task=D-1 round=1 must=0 should=0 notes=2",
        "approve with notes",
    ] {
        assert!(verdict::parse(bad).is_none(), "{bad}");
    }
    let old = verdict::parse("approve").expect("bare");
    assert!(old.counts.is_none());
    let carried = format!("approve task=design-88 round=2 must=0 should=1 carried-from={sha}");
    assert!(verdict::parse(&carried).is_some());
}

#[test]
fn findings_are_the_items_under_must_fix_and_should_fix() {
    let notes = "Checked.\n\nMUST FIX\n1. one\n   more on one\n2) two\n\nShould fix:\n- three\n\nNOTES\n- not counted\n";
    assert_eq!(verdict::findings(notes), (2, 1));
    assert_eq!(verdict::findings("All good."), (0, 0));
    assert_eq!(
        verdict::first_word("approve task=D-1 round=1\nx"),
        "approve"
    );
}

const LAND: &str = "D-91 Builder line: no wall clock in tests\n\nTask: D-91\nCheck-Warnings: S-4=1, S-17=1\nLesson: lesson-4 added\nLesson: lesson-1 removed\nEvidence: B-31, D-50, 3f2a9c1\nRetro: D-88\n";

#[test]
fn a_land_message_parses_to_the_example() {
    let rows = land_lines::parse(LAND);
    if let Some(want) = example("repo-land") {
        assert_eq!(object(&rows), want);
    }
    assert!(land_lines::parse("x\n\nno task here\n").is_empty());
    let old = object(&land_lines::parse("D-1 t\n\nTask: D-1\n"));
    assert_eq!(old, json!({"task": "D-1"}));
}

#[test]
fn the_land_carries_the_builders_lines_once_and_counts_warnings() {
    let messages = "a\n\nLesson: lesson-4 added\nEvidence: D-50\n\nb\n\nEvidence: D-50\nOwner-Approved: msg-20261219-4\nTask: D-1\n";
    assert_eq!(
        land_lines::carried(messages),
        [
            "Lesson: lesson-4 added",
            "Evidence: D-50",
            "Owner-Approved: msg-20261219-4"
        ]
    );
    assert_eq!(land_lines::warnings_line(&[]), "Check-Warnings: none");
    let two = [("S-4".to_owned(), 1), ("S-17".to_owned(), 2)];
    assert_eq!(
        land_lines::warnings_line(&two),
        "Check-Warnings: S-4=1, S-17=2"
    );
}

const LESSON: &str = "- A test reads no wall clock or run date. (lesson-4; why: B-31, design-50; look again: 2027-03-31)";

#[test]
fn a_lesson_line_parses_to_the_example_and_bad_tags_do_not() {
    let rows = lesson::parse(&judge(), LESSON).expect("lesson");
    if let Some(want) = example("repo-lesson") {
        assert_eq!(object(&rows), want);
    }
    for bad in [
        "- T. (lesson-4; why: B-31)",
        "- T. (lesson-4; why: ; look again: 2027-03-31)",
        "- T. (lesson-4; why: the build broke; look again: 2027-03-31)",
        "- T. (lesson-4; why: B-31; look again: 31/03/2027)",
        "- T. (LS-4; why: B-31; look again: 2027-03-31)",
        "- T (lesson-1; why: B-1; look again: 2027-01-01) (lesson-4; why: B-31; look again: 2027-03-31)",
    ] {
        assert!(lesson::parse(&judge(), bad).is_none(), "{bad}");
    }
    assert_eq!(
        lesson::in_file(&judge(), &format!("# r\n\n{LESSON}\n"))[0].0,
        3
    );
}

fn insert(db: &Connection, s: &Source) {
    for r in &s.rows {
        db.execute(
            "INSERT INTO items VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![s.kind, s.source, s.n, s.at, r.key, r.idx, r.value],
        )
        .expect("insert");
    }
}

fn rows(db: &Connection, sql: &str) -> Vec<String> {
    let mut statement = db.prepare(sql).expect(sql);
    let found = statement
        .query_map([], |r| r.get::<_, String>(0))
        .expect(sql);
    found.map(|r| r.expect("row")).collect()
}

const NOTES: [(&str, &str, &str); 3] = [
    (
        "r1",
        "2026-12-19T10:00:00Z",
        "changes task=D-91 round=1 must=1 should=0\nMUST FIX\n1. breaks lesson-4\n",
    ),
    (
        "r2",
        "2026-12-21T10:00:00Z",
        "changes task=D-92 round=1 must=1 should=0\nMUST FIX\n1. lesson-4 again, not lesson-40\n",
    ),
    ("r3", "2026-12-22T10:00:00Z", "approve\nold note\n"),
];

fn seeded() -> Connection {
    let db = crate::store::open(":memory:").expect("open");
    let at = Some("2026-12-20T10:00:00Z".to_owned());
    insert(&db, &Source::new("land", "c1", at, land_lines::parse(LAND)));
    for (sha, at, text) in NOTES {
        let items = super::history::verdict_rows(text).expect("verdict");
        insert(&db, &Source::new("verdict", sha, Some(at.into()), items));
    }
    let lesson = lesson::parse(&judge(), LESSON).expect("lesson");
    let mut tag = Source::new("lesson", "docs/roles/builder.md", None, lesson);
    tag.n = 12;
    insert(&db, &tag);
    db
}

#[test]
fn indexed_items_fill_the_review_land_and_lesson_views() {
    let db = seeded();
    let warn = "SELECT rule || '=' || count FROM land_warnings ORDER BY idx";
    assert_eq!(rows(&db, warn), ["S-4=1", "S-17=1"]);
    let lands = "SELECT task || ' ' || warnings FROM lands";
    assert_eq!(rows(&db, lands), ["D-91 2"]);
    let count = "SELECT task || ' ' || rounds || ' ' || must FROM task_reviews ORDER BY task";
    assert_eq!(rows(&db, count), ["D-91 1 1", "D-92 1 1"]);
    let bare = "SELECT verdict || ' ' || COALESCE(task, '-') FROM reviews WHERE sha = 'r3'";
    assert_eq!(rows(&db, bare), ["approve -"]);
    let counts = "SELECT lesson || ' ' || cited || ' ' || recurred || ' ' || line FROM lesson_counts JOIN lessons ON id = lesson";
    assert_eq!(rows(&db, counts), ["lesson-4 2 1 12"]);
}

#[test]
fn a_carried_approval_names_its_source_and_keeps_its_counts() {
    let sha = "b".repeat(40);
    let note = "approve task=D-1 round=2 must=0 should=1\nfine";
    let carried = verdict::carry(note, &sha);
    assert_eq!(
        carried,
        format!("approve task=D-1 round=2 must=0 should=1 carried-from={sha}\nfine")
    );
    assert_eq!(verdict::carry("approve\nold", &sha), "approve\nold");
}

fn task(db: &Connection, n: u32, fields: &[(&str, &str)]) {
    let path = format!("records/tasks/t-{n}.md");
    db.execute(
        "INSERT INTO files (path, kind) VALUES (?1, 'task')",
        [&path],
    )
    .expect("file");
    for (key, value) in fields {
        let idx = if *key == "from" { 0 } else { -1 };
        db.execute(
            "INSERT INTO fields VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![path, key, idx, value],
        )
        .expect("field");
    }
}

const GOAL: [(&str, &str); 3] = [("id", "goal-1"), ("kind", "goal"), ("state", "open")];
const CHILD: [(&str, &str); 5] = [
    ("id", "feat-2"),
    ("kind", "feat"),
    ("state", "done"),
    ("parent", "goal-1"),
    ("done", "2026-12-10"),
];
const LATER: [[(&str, &str); 4]; 2] = [
    [
        ("id", "retro-3"),
        ("kind", "retro"),
        ("state", "done"),
        ("opened", "2026-12-11"),
    ],
    [
        ("id", "retro-5"),
        ("kind", "retro"),
        ("state", "open"),
        ("opened", "2026-12-11"),
    ],
];
const FIX: [(&str, &str); 6] = [
    ("id", "docs-4"),
    ("kind", "docs"),
    ("state", "done"),
    ("title", "A line"),
    ("from", "retro-3"),
    ("done", "2026-12-12"),
];

#[test]
fn retro_due_names_ended_goals_and_planned_retros_and_adapted_lists_tier_0_lands() {
    let db = crate::store::open(":memory:").expect("open");
    task(&db, 1, &GOAL);
    task(&db, 2, &CHILD);
    assert_eq!(
        super::retro::lines(&db).expect("lines"),
        "- **Retro due:** goal-1 ended 2026-12-10\n- **Adapted:** no retro yet"
    );
    task(&db, 3, &LATER[0]);
    task(&db, 4, &FIX);
    task(&db, 5, &LATER[1]);
    assert_eq!(
        super::retro::lines(&db).expect("lines"),
        "- **Retro due:** planned: retro-5\n- **Adapted:** since retro-3: docs-4 A line"
    );
}
