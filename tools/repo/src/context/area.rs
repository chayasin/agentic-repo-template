use rusqlite::{Connection, OptionalExtension, params};

const AREA: &str = "SELECT n.area, a.path FROM fields x
  JOIN area_names n ON n.name = x.value
  JOIN areas a ON a.name = n.area
  WHERE x.path = ?1 AND x.key = 'area' AND x.idx = -1";

const READS: &str = "SELECT 'read      ' || path FROM area_docs WHERE area = ?1
UNION ALL
SELECT 'read      ' || path FROM folder_agents WHERE area = ?1
UNION ALL
SELECT 'in force  ' || f.path FROM files f
  JOIN fields x ON x.path = f.path AND x.key = 'area' AND x.idx = -1
  JOIN area_names n ON n.name = x.value AND n.area = ?1
  JOIN fields s ON s.path = f.path AND s.key = 'status' AND s.idx = -1
  WHERE f.kind = 'adr' AND s.value = 'accepted'";

pub fn lines(db: &Connection, task: &str) -> rusqlite::Result<Option<(String, Vec<String>)>> {
    let Some((name, file)) = db
        .query_row(AREA, [task], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .optional()?
    else {
        return Ok(None);
    };
    let mut statement = db.prepare(READS)?;
    let mut out = vec![format!("read      {file}")];
    out.extend(statement.query_map(params![name], |r| r.get(0))?.flatten());
    Ok(Some((name, out)))
}

pub fn print(db: &Connection, task: &str) {
    if let Ok(Some((name, lines))) = lines(db, task) {
        println!("\n## area: {name}");
        for line in lines {
            println!("{line}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_by_an_alias_gets_the_area_its_docs_rules_and_adrs_in_force() {
        let (_dir, db) = crate::check::areas::tests::indexed(&[
            (
                "records/tasks/2026/12/feat-7-a.md",
                "---\nid: feat-7\narea: invoicing\n---\n# feat-7 — A\n",
            ),
            (
                "docs/adr/2026/12/adr-3-cents.md",
                "---\nid: adr-3\nstatus: accepted\narea: billing\n---\n# adr-3 — Cents\n",
            ),
            (
                "docs/adr/2026/12/adr-4-floats.md",
                "---\nid: adr-4\nstatus: proposed\narea: billing\n---\n# adr-4 — Floats\n",
            ),
        ]);
        let (name, got) = lines(&db, "records/tasks/2026/12/feat-7-a.md")
            .expect("query")
            .expect("area");
        assert_eq!(name, "billing");
        assert_eq!(
            got,
            [
                "read      docs/areas/billing.md",
                "read      docs/billing.md",
                "read      packages/billing/AGENTS.md",
                "in force  docs/adr/2026/12/adr-3-cents.md",
            ]
        );
        assert!(
            lines(&db, "docs/areas/billing.md")
                .expect("query")
                .is_none()
        );
    }
}
