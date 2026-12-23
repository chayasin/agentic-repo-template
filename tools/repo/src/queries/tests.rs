use super::*;
use crate::store::open;

fn seeded() -> Connection {
    let db = open(":memory:").expect("open");
    db.execute_batch(
        "INSERT INTO files VALUES ('docs/a.md','doc','A','',1,1,1),('src/zip.ts','code','zip','',1,1,1),('src/zip.test.ts','code','z','',1,1,1),('src/README.md','doc','R','',1,1,1),('tests/flow.rs','code','f','',1,1,1),('src/queries/tests.rs','code','t','',1,1,1);
         INSERT INTO defines VALUES ('records/d-1.md','D-1',1);
         INSERT INTO mentions VALUES ('records/d-1.md','D-1',1),('docs/a.md','D-1',3),('docs/a.md','D-1',9),('tests/flow.rs','D-1',4),('src/queries/tests.rs','D-1',7),('docs/a.md','ADR-0001',2);
         INSERT INTO links VALUES ('docs/a.md','docs/b.md','',5);
         INSERT INTO symbols VALUES ('src/zip.ts','ZipFile','type',2);
         INSERT INTO imports VALUES ('src/main.ts','src/zip.ts','ZipFile',1);",
    )
    .expect("seed");
    db
}

fn lines(list: &[Relation]) -> Vec<String> {
    list.iter().map(show).collect()
}

#[test]
fn an_id_gives_its_definition_then_one_line_per_file_with_a_count() {
    let db = seeded();
    let got = lines(&related(&db, &Ids::standard(), "D-1", false).expect("related"));
    assert_eq!(
        got,
        [
            "defined in   records/d-1.md:1",
            "named in     docs/a.md:3  x2"
        ]
    );
}

#[test]
fn test_files_show_only_when_all_is_given() {
    let db = seeded();
    let got = lines(&related(&db, &Ids::standard(), "D-1", true).expect("related"));
    assert!(
        got.contains(&"named in     tests/flow.rs:4".to_string()),
        "{got:?}"
    );
}

#[test]
fn a_file_gives_links_imports_tests_and_its_map() {
    let db = seeded();
    assert_eq!(
        lines(&related(&db, &Ids::standard(), "docs/a.md", false).expect("related")),
        [
            "links to     docs/b.md:5",
            "names        D-1:3",
            "names        D-1:9",
            "names        ADR-0001:2"
        ]
    );
    assert_eq!(
        lines(&related(&db, &Ids::standard(), "src/zip.ts", false).expect("related")),
        [
            "imported by  src/main.ts:1",
            "tested by    src/zip.test.ts:1",
            "mapped in    src/README.md:1"
        ]
    );
}

#[test]
fn a_symbol_gives_where_it_is_defined_and_who_imports_it() {
    let db = seeded();
    assert_eq!(
        lines(&symbol(&db, "ZipFile").expect("symbol")),
        ["defined in   src/zip.ts:2", "used in      src/main.ts:1"]
    );
}

#[test]
fn sql_answers_a_select_and_refuses_anything_else() {
    let db = seeded();
    assert_eq!(
        sql(&db, "select count(*) as n from files", true).expect("sql"),
        ["{\"n\":6}"]
    );
    assert!(sql(&db, "delete from files", false).is_err());
    assert!(sql(&db, "select 1; delete from files", false).is_err());
    assert!(sql(&db, "with x as (select 1) delete from files", false).is_err());
    assert_eq!(
        sql(&db, "select count(*) as n from files", false).expect("sql"),
        ["n", "6"]
    );
    let cells = "select 'a\tb' as \"x y\", NULL as z, 'line\none' as w, 1.5 as r, 'c:\\d' as s";
    assert_eq!(
        sql(&db, cells, false).expect("sql"),
        ["x y\tz\tw\tr\ts", "a\\tb\t\tline\\none\t1.5\tc:\\\\d"]
    );
}
