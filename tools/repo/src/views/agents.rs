pub const FOLDER_AGENTS: &str = r#"CREATE VIEW folder_agents AS
SELECT CAST(substr(f.path, 1, length(f.path) - 9) AS TEXT) AS folder,
  CAST(f.path AS TEXT) AS path,
  CAST(MAX(CASE WHEN x.key = 'area' THEN x.value END) AS TEXT) AS area,
  CAST(EXISTS (SELECT 1 FROM files c
    WHERE c.path = substr(f.path, 1, length(f.path) - 9) || 'CLAUDE.md') AS INTEGER) AS has_claude
FROM files f LEFT JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'agents'
GROUP BY f.path;

CREATE VIEW folder_agent_rules AS
SELECT g.folder AS folder, g.area AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS rule
FROM folder_agents g JOIN fields x ON x.path = g.path AND x.key = 'rules';

CREATE VIEW file_agents AS
SELECT f.path AS path, g.path AS agents, g.area AS area,
  CAST(length(g.folder) - length(replace(g.folder, '/', '')) AS INTEGER) AS depth
FROM files f JOIN folder_agents g ON substr(f.path, 1, length(g.folder)) = g.folder;
"#;
