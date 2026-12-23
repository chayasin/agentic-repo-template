pub const ROLES: &str = r#"CREATE VIEW roles AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(MAX(CASE WHEN x.key = 'model' THEN x.value END) AS TEXT) AS model
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'role'
GROUP BY f.path;

CREATE VIEW role_tools AS
SELECT r.name AS role, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS tool
FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'tools';

CREATE VIEW role_reads AS
SELECT role, CAST(condition AS TEXT) AS condition, CAST(idx AS INTEGER) AS idx, CAST(path AS TEXT) AS path
FROM (
  SELECT r.name AS role, NULL AS condition, x.idx AS idx, x.value AS path
  FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'reads'
  UNION ALL
  SELECT r.name, substr(x.key, 11), x.idx, x.value
  FROM roles r JOIN fields x ON x.path = r.path AND substr(x.key, 1, 10) = 'readsWhen.'
);

CREATE VIEW role_areas AS
SELECT r.name AS role, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS area
FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'areas';
"#;

pub const KINDS: &str = r#"CREATE VIEW kinds AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(COALESCE(MAX(CASE WHEN x.key = 'branchType' THEN x.value END),
    MAX(CASE WHEN x.key = 'name' THEN x.value END)) AS TEXT) AS branch_type
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'task-kind'
GROUP BY f.path;

CREATE VIEW kind_steps AS
SELECT k.name AS kind, CAST(x.idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN x.key = 'steps.role' THEN x.value END) AS TEXT) AS role,
  CAST(MAX(CASE WHEN x.key = 'steps.gate' THEN x.value END) AS TEXT) AS gate
FROM kinds k JOIN fields x ON x.path = k.path AND x.key IN ('steps.role', 'steps.gate')
GROUP BY k.name, x.idx;

CREATE VIEW kind_sections AS
SELECT k.name AS kind, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS section
FROM kinds k JOIN fields x ON x.path = k.path AND x.key = 'sections';
"#;

pub const AREAS: &str = r#"CREATE VIEW areas AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(MAX(CASE WHEN x.key = 'owner' THEN x.value END) AS TEXT) AS owner,
  CAST(MAX(CASE WHEN x.key = 'status' THEN x.value END) AS TEXT) AS status,
  CAST(MAX(CASE WHEN x.key = 'parent' THEN x.value END) AS TEXT) AS parent
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'area'
GROUP BY f.path;

CREATE VIEW area_paths AS
SELECT a.name AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS prefix,
  CAST(x.key = 'exclude' AS INTEGER) AS excluded
FROM areas a JOIN fields x ON x.path = a.path AND x.key IN ('paths', 'exclude');

CREATE VIEW area_docs AS
SELECT a.name AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS path
FROM areas a JOIN fields x ON x.path = a.path AND x.key = 'docs';

CREATE VIEW area_names AS
SELECT a.name AS name, a.name AS area FROM areas a
UNION ALL
SELECT CAST(x.value AS TEXT), a.name FROM areas a JOIN fields x ON x.path = a.path AND x.key = 'aliases';

CREATE VIEW file_area AS
WITH hit AS (
  SELECT f.path AS path, p.area AS area, length(p.prefix) AS len
  FROM files f
  JOIN area_paths p ON p.excluded = 0
  JOIN areas a ON a.name = p.area AND a.status <> 'retired'
  WHERE (f.path = p.prefix OR (substr(p.prefix, -1) = '/' AND substr(f.path, 1, length(p.prefix)) = p.prefix))
    AND NOT EXISTS (
      SELECT 1 FROM area_paths e
      WHERE e.area = p.area AND e.excluded = 1
        AND (f.path = e.prefix OR (substr(e.prefix, -1) = '/' AND substr(f.path, 1, length(e.prefix)) = e.prefix)))
)
SELECT h.path AS path, h.area AS area FROM hit h
WHERE h.len = (SELECT MAX(o.len) FROM hit o WHERE o.path = h.path);
"#;

pub const CHAPTERS: &str = r#"CREATE VIEW chapters AS
WITH c AS (
  SELECT f.path AS path, substr(f.path, length(rtrim(f.path, replace(f.path, '/', ''))) + 1) AS file,
    MAX(CASE WHEN x.key = 'milestone' THEN x.value END) AS milestone,
    MAX(CASE WHEN x.key = 'from' THEN x.value END) AS from_date,
    MAX(CASE WHEN x.key = 'to' THEN x.value END) AS to_date,
    MAX(CASE WHEN x.key = 'by' THEN x.value END) AS by_task,
    MAX(CASE WHEN x.key = 'ends' THEN x.value END) AS ends
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'chapter'
  GROUP BY f.path
)
SELECT CAST(path AS TEXT) AS path, CAST(substr(file, 1, 2) AS INTEGER) AS n,
  CAST(milestone AS TEXT) AS milestone, CAST(from_date AS TEXT) AS from_date,
  CAST(to_date AS TEXT) AS to_date, CAST(by_task AS TEXT) AS by_task,
  CAST(COALESCE(ends = 'true', 0) AS INTEGER) AS ends
FROM c;

CREATE VIEW chapter_frozen AS
SELECT c.path AS chapter, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS path
FROM chapters c JOIN fields x ON x.path = c.path AND x.key = 'frozen';
"#;
