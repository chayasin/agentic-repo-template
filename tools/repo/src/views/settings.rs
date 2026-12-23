pub const SETTINGS: &str = r#"CREATE VIEW settings AS
SELECT CAST(x.key AS TEXT) AS key, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS value
FROM files f JOIN fields x ON x.path = f.path
WHERE f.kind = 'settings';

CREATE VIEW places AS
SELECT CAST(substr(key, 8) AS TEXT) AS name, CAST(value AS TEXT) AS path
FROM settings
WHERE key GLOB 'places.*' AND key <> 'places.description';

CREATE VIEW milestones AS
SELECT CAST(idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN key = 'tasks.milestones.id' THEN value END) AS TEXT) AS id,
  CAST(MAX(CASE WHEN key = 'tasks.milestones.title' THEN value END) AS TEXT) AS title,
  CAST(MAX(CASE WHEN key = 'tasks.milestones.prefix' THEN value END) AS TEXT) AS prefix,
  CAST(MAX(CASE WHEN key = 'tasks.milestones.list' THEN value END) AS TEXT) AS list,
  CAST(MAX(CASE WHEN key = 'tasks.milestones.due' THEN value END) AS TEXT) AS due
FROM settings
WHERE key GLOB 'tasks.milestones.*'
GROUP BY idx;

CREATE VIEW task_states AS
SELECT CAST(idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN key IN ('tasks.states', 'tasks.states.name') THEN value END) AS TEXT) AS name,
  CAST(COALESCE(MAX(CASE WHEN key = 'tasks.states.like' THEN value END),
    MAX(CASE WHEN key IN ('tasks.states', 'tasks.states.name') THEN value END)) AS TEXT) AS core
FROM settings
WHERE key IN ('tasks.states', 'tasks.states.name', 'tasks.states.like')
GROUP BY idx;

CREATE VIEW flow_knobs AS
WITH k AS (
  SELECT substr(key, 15) AS rest, value FROM settings WHERE key GLOB 'flow.profiles.*.*'
)
SELECT CAST(substr(rest, 1, instr(rest, '.') - 1) AS TEXT) AS profile,
  CAST(substr(rest, instr(rest, '.') + 1) AS TEXT) AS knob,
  CAST(value AS TEXT) AS value,
  CAST(substr(rest, 1, instr(rest, '.') - 1) =
    (SELECT value FROM settings WHERE key = 'flow.profile') AS INTEGER) AS active
FROM k;

CREATE VIEW adapt AS
SELECT CAST(COALESCE(MAX(CASE WHEN key = 'adapt.themeRepeat' THEN value END), 2) AS INTEGER) AS theme_repeat,
  CAST(MAX(CASE WHEN key = 'adapt.chapterDays' THEN value END) AS INTEGER) AS chapter_days,
  CAST(MAX(CASE WHEN key = 'adapt.staleAfterLands' THEN value END) AS INTEGER) AS stale_after_lands,
  CAST(MAX(CASE WHEN key = 'context.budgetBytes' THEN value END) AS INTEGER) AS budget_bytes
FROM settings;

CREATE VIEW template AS
SELECT CAST(MAX(CASE WHEN key = 'template.repo' THEN value END) AS TEXT) AS repo,
  CAST(MAX(CASE WHEN key = 'template.version' THEN value END) AS TEXT) AS version,
  CAST(MAX(CASE WHEN key = 'template.commit' THEN value END) AS TEXT) AS "commit",
  CAST(MAX(CASE WHEN key = 'template.applied' THEN value END) AS TEXT) AS applied
FROM settings
WHERE key GLOB 'template.*';

CREATE VIEW adapt_children AS
SELECT CAST(idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN key = 'adapt.children.name' THEN value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN key = 'adapt.children.repo' THEN value END) AS TEXT) AS repo
FROM settings
WHERE key IN ('adapt.children.name', 'adapt.children.repo')
GROUP BY idx;

CREATE VIEW models AS
SELECT CAST(idx AS INTEGER) AS idx, CAST(value AS TEXT) AS name
FROM settings WHERE key = 'models.names';

CREATE VIEW setting_paths AS
SELECT CAST(substr(key, 1, length(key) - 6) AS TEXT) AS setting, CAST(idx AS INTEGER) AS idx,
  CAST(value AS TEXT) AS path
FROM settings
WHERE key IN ('ownerPaths.paths', 'ownerGated.paths', 'core.paths');

CREATE VIEW owner_gated_fields AS
SELECT CAST(idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN key = 'ownerGated.fields.path' THEN value END) AS TEXT) AS path,
  CAST(MAX(CASE WHEN key = 'ownerGated.fields.field' THEN value END) AS TEXT) AS field,
  CAST(MAX(CASE WHEN key = 'ownerGated.fields.value' THEN value END) AS TEXT) AS value
FROM settings
WHERE key GLOB 'ownerGated.fields.*'
GROUP BY idx;

CREATE VIEW id_words AS
SELECT CAST(value AS TEXT) AS word, CAST(NULL AS TEXT) AS alias
FROM settings WHERE key = 'ids.reserved'
UNION ALL
SELECT CAST(value AS TEXT), CAST(substr(key, 13) AS TEXT)
FROM settings WHERE key GLOB 'ids.aliases.*';

CREATE VIEW check_profiles AS
WITH r AS (
  SELECT substr(key, 24) AS rest, value FROM settings WHERE key GLOB 'checkProfiles.profiles.*.*'
), s AS (
  SELECT substr(rest, 1, instr(rest, '.') - 1) AS profile, substr(rest, instr(rest, '.') + 1) AS part,
    value FROM r
)
SELECT CAST(p.profile AS TEXT) AS profile, CAST(p.value AS TEXT) AS path, CAST(o.value AS TEXT) AS rule
FROM s p JOIN s o ON o.profile = p.profile AND o.part = 'off'
WHERE p.part = 'paths';
"#;
