# Conventions: what each agent reads

*Part of [Conventions](README.md), §10. Agent reads only what work needs. Built to last ([AGENTS.md rule 11](../../AGENTS.md)): last section = fixed vs settings.*

## 10. Context by role

Read AGENTS.md, your role's file in [docs/roles/](../roles/README.md), the task. Not all `docs/`.

*2026-12-19, design-79: the roles moved to [docs/roles/](../roles/README.md), one file each, the one home of
model, tools, reading list and brief lines. 2026-12-19, design-84: `just context` reads the role files; the
table of roles, their models and reading lists is generated into [docs/roles/](../roles/README.md#the-roles).*

## A task's prompt

Four parts, in order:

1. **Role**: brings its list.
2. **Task**: ID, done-when, result location.
3. **Files**: `just related` output, no guess.
4. **Limits**: no `human_review/`, other tasks' files; when to stop and ask.

Never copy role list into prompt.

**Start with `just context <ID> <role>`**: task, its messages, related files, role list, the task's area (its file, docs, folder `AGENTS.md`, ADRs in force), limits, one call (2026-12-19, design-89: the area).

## Where it lives

- **Role file = one home**: [docs/roles/](../roles/README.md). Claude Code, Cursor, Codex reach it via AGENTS.md.
- **Claude Code agents**: `.claude/agents/<role>.md`: name, when-to-use line, model, tools, "read docs/roles/<role>.md". No procedure. Generated from the role file by `just lists`, but not for a role on `model: inherit` (the session itself).

## What is fixed, and what is a setting

| | What | Change |
|---|---|---|
| Fixed | Read AGENTS.md, role file, task only; one home for lists; four prompt parts | Owner only, dated clause here |
| Settings | Roles, lists, models: [docs/roles/](../roles/README.md) | Role file, by its tier, in same change adding doc it names |
| Growth | New role: file in `docs/roles/` | Reviewed change |
