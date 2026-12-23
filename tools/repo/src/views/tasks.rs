pub const TASKS: &str = r#"CREATE VIEW tasks AS
WITH t AS (
  SELECT f.path AS path,
    MAX(CASE WHEN x.key = 'id' THEN x.value END) AS id,
    MAX(CASE WHEN x.key = 'kind' THEN x.value END) AS kind,
    MAX(CASE WHEN x.key = 'milestone' THEN x.value END) AS milestone,
    MAX(CASE WHEN x.key = 'state' THEN x.value END) AS state,
    MAX(CASE WHEN x.key = 'title' THEN x.value END) AS title,
    MAX(CASE WHEN x.key = 'parent' THEN x.value END) AS parent,
    MAX(CASE WHEN x.key = 'area' THEN x.value END) AS area,
    MAX(CASE WHEN x.key = 'next' THEN x.value END) AS next,
    MAX(CASE WHEN x.key = 'opened' THEN x.value END) AS opened,
    MAX(CASE WHEN x.key = 'started' THEN x.value END) AS started,
    MAX(CASE WHEN x.key = 'done' THEN x.value END) AS done,
    MAX(CASE WHEN x.key = 'alias' THEN x.value END) AS alias
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'task'
  GROUP BY f.path
)
SELECT CAST(id AS TEXT) AS id,
  CAST(substr(id, instr(id, '-') + 1) AS INTEGER) AS n,
  CAST(kind AS TEXT) AS kind,
  CAST(milestone AS TEXT) AS milestone, CAST(state AS TEXT) AS state, CAST(title AS TEXT) AS title,
  CAST(parent AS TEXT) AS parent, CAST(area AS TEXT) AS area, CAST(next AS INTEGER) AS next,
  CAST(opened AS TEXT) AS opened, CAST(started AS TEXT) AS started, CAST(done AS TEXT) AS done,
  CAST(alias AS TEXT) AS alias, CAST(path AS TEXT) AS path
FROM t;

CREATE VIEW task_links AS
SELECT t.id AS task, CAST(x.key AS TEXT) AS field, CAST(MAX(x.idx, 0) AS INTEGER) AS idx,
  CAST(x.value AS TEXT) AS target
FROM tasks t JOIN fields x ON x.path = t.path
  AND x.key IN ('from', 'blocked_by', 'for', 'undoes', 'result') AND x.value <> '';

CREATE VIEW task_sections AS
SELECT t.id AS task, CAST(s.heading AS TEXT) AS heading, CAST(s.line AS INTEGER) AS line
FROM tasks t JOIN sections s ON s.path = t.path
WHERE s.heading <> t.id || ' — ' || t.title;

CREATE VIEW task_steps AS
SELECT t.id AS task,
  CAST((length(s.body) - length(replace(s.body, char(10) || '- [x] ', ''))) / 7 AS INTEGER) AS done,
  CAST((length(s.body) - length(replace(s.body, char(10) || '- [x] ', ''))) / 7
    + (length(s.body) - length(replace(s.body, char(10) || '- [ ] ', ''))) / 7 AS INTEGER) AS total
FROM tasks t JOIN sections s ON s.path = t.path AND s.heading = 'Steps';
"#;
