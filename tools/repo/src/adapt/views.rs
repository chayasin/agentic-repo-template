pub const VERDICTS: &str = r#"CREATE VIEW reviews AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(MAX(i.at) AS TEXT) AS at,
  CAST(MAX(CASE WHEN i.key = 'task' THEN i.value END) AS TEXT) AS task,
  CAST(MAX(CASE WHEN i.key = 'verdict' THEN i.value END) AS TEXT) AS verdict,
  CAST(MAX(CASE WHEN i.key = 'round' THEN i.value END) AS INTEGER) AS round,
  CAST(MAX(CASE WHEN i.key = 'must' THEN i.value END) AS INTEGER) AS must,
  CAST(MAX(CASE WHEN i.key = 'should' THEN i.value END) AS INTEGER) AS should,
  CAST(MAX(CASE WHEN i.key = 'carried-from' THEN i.value END) AS TEXT) AS carried_from
FROM items i
WHERE i.kind = 'verdict' AND i.idx = -1
GROUP BY i.source;

CREATE VIEW task_reviews AS
SELECT task,
  CAST(COUNT(*) AS INTEGER) AS rounds,
  CAST(SUM(verdict = 'changes') AS INTEGER) AS changes,
  CAST(SUM(must) AS INTEGER) AS must,
  CAST(SUM(should) AS INTEGER) AS should
FROM reviews
WHERE carried_from IS NULL AND task IS NOT NULL
GROUP BY task;

CREATE VIEW review_notes AS
SELECT r.sha AS sha, r.at AS at, r.task AS task, r.verdict AS verdict, CAST(i.value AS TEXT) AS notes
FROM reviews r
JOIN items i ON i.kind = 'verdict' AND i.source = r.sha AND i.key = 'notes' AND i.idx = -1;
"#;

pub const LANDS: &str = r#"CREATE VIEW lands AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(MAX(i.at) AS TEXT) AS at,
  CAST(MAX(CASE WHEN i.key = 'task' THEN i.value END) AS TEXT) AS task,
  CAST(MAX(CASE WHEN i.key = 'warnings' THEN i.value END) AS INTEGER) AS warnings,
  CAST(MAX(CASE WHEN i.key = 'retro' THEN i.value END) AS TEXT) AS retro,
  CAST(MAX(CASE WHEN i.key = 'treeMove' THEN i.value END) AS TEXT) AS tree_move
FROM items i
WHERE i.kind = 'land' AND i.idx = -1
GROUP BY i.source;

CREATE VIEW land_warnings AS
SELECT CAST(r.source AS TEXT) AS sha, CAST(r.idx AS INTEGER) AS idx, CAST(r.value AS TEXT) AS rule,
  CAST(c.value AS INTEGER) AS count
FROM items r
JOIN items c ON c.kind = 'land' AND c.source = r.source AND c.idx = r.idx AND c.key = 'checkWarnings.count'
WHERE r.kind = 'land' AND r.key = 'checkWarnings.rule';

CREATE VIEW land_lessons AS
SELECT CAST(l.source AS TEXT) AS sha, CAST(l.idx AS INTEGER) AS idx, CAST(l.value AS TEXT) AS lesson,
  CAST(a.value AS TEXT) AS action
FROM items l
JOIN items a ON a.kind = 'land' AND a.source = l.source AND a.idx = l.idx AND a.key = 'lessons.action'
WHERE l.kind = 'land' AND l.key = 'lessons.id';

CREATE VIEW land_refs AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(CASE i.key WHEN 'evidence' THEN 'Evidence' WHEN 'ownerApproved' THEN 'Owner-Approved'
    ELSE 'Renumber' END AS TEXT) AS line,
  CAST(i.idx AS INTEGER) AS idx, CAST(i.value AS TEXT) AS value
FROM items i
WHERE i.kind = 'land' AND i.key IN ('evidence', 'ownerApproved', 'renumber');
"#;

pub const LESSONS: &str = r#"CREATE VIEW lessons AS
SELECT CAST(MAX(CASE WHEN i.key = 'id' THEN i.value END) AS TEXT) AS id,
  CAST(i.source AS TEXT) AS path,
  CAST(i.n AS INTEGER) AS line,
  CAST(MAX(CASE WHEN i.key = 'text' THEN i.value END) AS TEXT) AS text,
  CAST(MAX(CASE WHEN i.key = 'lookAgain' THEN i.value END) AS TEXT) AS look_again
FROM items i
WHERE i.kind = 'lesson' AND i.idx = -1
GROUP BY i.source, i.n;

CREATE VIEW lesson_why AS
SELECT l.id AS lesson, CAST(i.idx AS INTEGER) AS idx, CAST(i.value AS TEXT) AS ref
FROM lessons l
JOIN items i ON i.kind = 'lesson' AND i.source = l.path AND i.n = l.line AND i.key = 'why';

CREATE VIEW lesson_counts AS
WITH named AS (
  SELECT l.id AS id, r.verdict AS verdict, r.at AS at
  FROM lessons l JOIN review_notes r ON (r.notes || ' ') GLOB '*' || l.id || '[^0-9]*'
),
added AS (
  SELECT x.lesson AS id, MIN(a.at) AS at
  FROM land_lessons x JOIN lands a ON a.sha = x.sha
  WHERE x.action = 'added'
  GROUP BY x.lesson
)
SELECT l.id AS lesson, l.path AS path, l.look_again AS look_again, CAST(d.at AS TEXT) AS added,
  CAST((SELECT COUNT(*) FROM named n WHERE n.id = l.id) AS INTEGER) AS cited,
  CAST((SELECT COUNT(*) FROM named n WHERE n.id = l.id AND n.verdict = 'changes'
    AND n.at > COALESCE(d.at, '')) AS INTEGER) AS recurred
FROM lessons l LEFT JOIN added d ON d.id = l.id;
"#;
