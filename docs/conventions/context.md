# Conventions: what each agent reads

*Part of [Conventions](README.md), §10. Agent reads only what work needs. Built to last ([AGENTS.md rule 11](../../AGENTS.md)): last section = fixed vs settings.*

## 10. Context by role

Read AGENTS.md, role list below, task. Not all `docs/`.

| Role | Reads first | Reads when it applies | Model |
|---|---|---|---|
| **Code**: building module | [Workflow §6](../workflow/agents.md) (the brief's lines), [Code structure](../design/code-structure.md), [§2 to §7](code.md), [§9](simple-code.md), contract crossed | [Workflow §4](../workflow/checks-and-done.md) if contract changes | sonnet |
| **Code review** | [Workflow §6](../workflow/agents.md), [§9](../workflow/code-review.md), [§2 to §7](code.md), [§9](simple-code.md), task, diff | Contract, part page diff touches; [principles](../principles.md) if hard rule touched | opus. Writes only its verdict: `just review <ID> approve\|changes "<notes>"` |
| **Coordinator**: lands, records, starts and stops agents | [Workflow §6](../workflow/agents.md), [§10](../workflow/branches.md), [§2](../workflow/from-message-to-task.md) | [ADR-0010](../adr/0010-the-reviewer-gives-the-verdict-and-never-lands-the.md) | the session's |
| **Contracts** | `docs/contracts/`, [workflow §4](../workflow/checks-and-done.md) | Code part each side | opus |
| **Docs**: write or change doc | [Docs](docs.md), [headers](headers.md), [workflow §7](../workflow/changing-docs-and-tree.md) | [Workflow §8](../workflow/changing-docs-and-tree.md) if files move | sonnet |
| **Research** | [Docs: writing](docs.md), [reference map](../reference/README.md) | Its question in [questions](../../records/questions/README.md) | sonnet; opus for decision |
| **Security** | [Principles](../principles.md) | Parts touching network, user data | opus |
| **Extraction**: copy, count, list | Role list, task; more only when it applies | — | haiku |
| {{More roles, e.g. UI: the design docs it reads}} | | | |

Dead builder: `just branches` flags claim idle over `staleHours`; `just abandon <ID>` frees task, keeps branch.

Models: build, write sonnet; judge (review, audit, contract, decision) opus; mechanical haiku.

## A task's prompt

Four parts, in order:

1. **Role**: brings its list.
2. **Task**: ID, done-when, result location.
3. **Files**: `just related` output, no guess.
4. **Limits**: no `human_review/`, other tasks' files; when to stop and ask.

Never copy role list into prompt.

**Start with `just context <ID> <role>`**: task, its messages, related files, role list, limits, one call.

## Where it lives

- **This table = one home.** Claude Code, Cursor, Codex read it via AGENTS.md.
- **Claude Code agents**: `.claude/agents/<role>.md`: name, when-to-use line, model, tools, "read your list in conventions §10". No procedure. Created on role's first use.

## What is fixed, and what is a setting

| | What | Change |
|---|---|---|
| Fixed | Read AGENTS.md, role list, task only; one home for lists; four prompt parts | Owner only, dated clause here |
| Settings | Roles, lists, models: table above | Edit row in same change adding doc it names |
| Growth | New role: row here, `.claude/agents/` file on first use | Reviewed change |
