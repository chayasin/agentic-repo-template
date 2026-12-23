@AGENTS.md

# Claude Code specifics

- Skills, hooks, subagents in `.claude/`; wrap repo scripts. Procedure written once, in `docs/` or script. Subagent = thin file `.claude/agents/<role>.md`, no procedure: role ([conventions §10](docs/conventions/context.md)), model.
- **Hooks** (`.claude/settings.json`): `SessionStart` prints [docs/status.md](docs/status.md); `PreToolUse` on edits runs `repo guard`: refuses `human_review/`, records outside main checkout on `main`. Edit, Write, NotebookEdit only; shell writes held at commit (S-10, S-14).
- Memory = `docs/`, not personal folder.
- **Replies to owner:** keywords, tables, fragments; no full sentences, no recaps, no restating what the owner knows; token-efficient (msg-20261219-26, msg-20261219-28).
- **Context.** State in repo (task, session Now, log); compact loses nothing. Early auto-compact: `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE` in local settings.
- **Local settings.** `.claude/settings.local.json`, git-excluded (`.git/info/exclude`): auto-compact threshold; off: synced claude.ai skills, plugins, connectors. Use `just find`, §10 instead. Text: [README.md](README.md).
