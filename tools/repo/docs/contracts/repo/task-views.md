# Contract: a task file, its views

*Status: draft, version 0.1, 2026-12-18, task D-75. The views of the [task](task.md) contract, apart
so each file stays short; the rules for views: [README](README.md#the-views).*

```sql
CREATE VIEW tasks AS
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
```

- `tasks` has one row a task file; `n` is the number of its ID, the one count ([IDs](ids.md)). A task
  opened before the move has the letter ID and no `kind`: `kind` is `NULL`, never guessed.
- `task_links` holds every list and the `result`: `field` is `from`, `blocked_by`, `for`, `undoes` or
  `result`; a scalar `result` is `idx` 0, an empty one no row.
- `task_sections` lists the `##` sections (the `#` heading left out): whether a task kept its brief is
  `SELECT 1 FROM task_sections WHERE task = ?1 AND heading = 'Brief'`.
- `task_steps` counts `- [x] ` and `- [ ] ` items at a line's start in `## Steps`: done and total, as
  `just progress` shows them (D-67). A task with no `## Steps` has no row.

Queries the tools need, each one statement:

| Question | Query |
|---|---|
| A goal's children | `SELECT * FROM tasks WHERE parent = ?1` |
| Bounces by kind, for the retro | `tasks` joined to `task_reviews` ([verdict](verdict.md)) on `id`, grouped by `kind` |
| What waits on the owner | `SELECT task FROM task_links WHERE field = 'blocked_by' AND target = 'owner'` |
| A task by an old ID | `SELECT path FROM tasks WHERE id = ?1 OR alias = ?1` |
