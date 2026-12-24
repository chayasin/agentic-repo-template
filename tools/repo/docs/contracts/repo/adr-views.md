# Contract: an ADR file's header, its views

*Part of [the ADR contract](adr.md).*

```sql
CREATE VIEW adrs AS
WITH a AS (
  SELECT f.path AS path,
    MAX(CASE WHEN x.key = 'id' THEN x.value END) AS id,
    MAX(CASE WHEN x.key = 'status' THEN x.value END) AS status,
    MAX(CASE WHEN x.key = 'date' THEN x.value END) AS date,
    MAX(CASE WHEN x.key = 'summary' THEN x.value END) AS summary,
    MAX(CASE WHEN x.key = 'status_note' THEN x.value END) AS status_note,
    MAX(CASE WHEN x.key = 'superseded_by' THEN x.value END) AS superseded_by,
    MAX(CASE WHEN x.key = 'area' THEN x.value END) AS area
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'adr'
  GROUP BY f.path
)
SELECT CAST(id AS TEXT) AS id,
  CAST(substr(id, instr(id, '-') + 1) AS INTEGER) AS n,
  CAST(CASE WHEN id NOT LIKE 'tadr-%'
      OR NOT EXISTS (SELECT 1 FROM a o WHERE o.id = 'adr-' || substr(a.id, 6))
    THEN 'ADR-' || printf('%04d', CAST(substr(id, instr(id, '-') + 1) AS INTEGER)) END AS TEXT) AS alias,
  CAST(status AS TEXT) AS status, CAST(date AS TEXT) AS date, CAST(summary AS TEXT) AS summary,
  CAST(COALESCE(status_note, '') AS TEXT) AS status_note,
  CAST(NULLIF(superseded_by, '') AS TEXT) AS superseded_by,
  CAST(area AS TEXT) AS area, CAST(path AS TEXT) AS path
FROM a;

CREATE VIEW adr_amends AS
SELECT d.id AS adr, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS amends
FROM adrs d JOIN fields x ON x.path = d.path AND x.key = 'amends';

CREATE VIEW adr_disagreements AS
SELECT d.id AS adr, d.superseded_by AS by,
  CAST(CASE
    WHEN s.id IS NULL THEN 'no such ADR'
    WHEN s.status <> 'accepted' THEN 'its successor is ' || s.status
    ELSE 'its successor does not amend it' END AS TEXT) AS problem
FROM adrs d LEFT JOIN adrs s ON s.id = d.superseded_by
WHERE d.superseded_by IS NOT NULL
  AND (s.id IS NULL OR s.status <> 'accepted'
    OR NOT EXISTS (SELECT 1 FROM adr_amends m WHERE m.adr = s.id AND m.amends = d.id));
```

`alias` is the old form, for `just find ADR-0011`: one ADR has it, `adr-n`, or `tadr-n` where no `adr-n` has that
number (else `NULL`). In force for an area, as `just lists` and `just
context` ask it: `SELECT * FROM adrs WHERE status = 'accepted' AND (area = ?1 OR area IS NULL)`.
`adr_disagreements` is empty in a tree the check passes. Tried on this repo's index: 14 ADRs, 10
accepted; none superseded yet, so no row.
