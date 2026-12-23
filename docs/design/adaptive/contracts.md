# The contracts: every new format, written before any build

*Part of [Phase 2](README.md), step 2. The way a contract is made: [workflow §4](../../workflow/checks-and-done.md#4-changing-a-contract).*

## The short answer

Phase 2 adds file kinds, header fields, commit lines and settings. Each is a **contract** before a line
of tool code: a doc in `docs/contracts/repo/`, a JSON Schema in `contracts/schemas/repo/`, and fixtures
in `contracts/fixtures/repo/`, valid and `.invalid.<case>`, which `repo contracts` already checks
(2026-12-19, feat-112: moved under the tool, docs in `tools/repo/docs/contracts/repo/`; each schema now has
one example and a cases file in `tools/repo/contracts/`, [format](../../../tools/repo/docs/contracts/README.md)). They
start as `0.x` drafts (§4 point 5): a change breaks nothing yet and needs no ADR. The `repo/` folder
keeps the template's own formats apart from a product's contracts.

Each contract answers: who writes it, who reads it, its fields with types and defaults, what makes it
invalid, one example, and **its typed SQLite view** in the index (the owner, R-20261218-17, -18).

## Files are the truth; SQLite is where they are queried

The files stay the truth ([tadr-4](../../adr/template/tadr-4-records-are-files-and-turso-indexes-them.md),
[tadr-5](../../adr/template/tadr-5-the-index-is-sqlite-with-fts5-built-into-bun.md)): every change is a reviewed
git diff, a revert is one commit, parallel worktrees merge. The index today holds every header field as
key and value rows (`fields`). Each contract adds a **typed view** over them, such as `roles(name,
model, tools)`, `lessons(id, file, why, look_again)`, `reviews(task, verdict, round, must, should)`, so
the retro's counts, the lessons list, the stale list and the status page are `just sql` queries, not
code that re-reads files. The view is part of the contract: its columns, types and source fields.

## The list

| # | Contract | File or place | Fields (draft) | Read by |
|---|---|---|---|---|
| 1 | **Role** | `docs/roles/<role>.md` header; body = brief lines | `name`, `description`, `model`, `tools`, `reads`, `readsWhen`, `areas` | `just context`, `just lists` (§10 table, `.claude/agents/`) |
| 2 | **Kind** | `docs/workflow/kinds/<kind>.md` header | `name`, `description`, `branchType`, `steps: [{role, gate}]`, `sections` (the POC check profile is in the settings, contract 13). 2026-12-18: `letter` gone, the name is the ID's word (D-70; [kind](../../../tools/repo/docs/contracts/repo/kind.md) 0.2) | `just task`, `just start`, `just next`, the check |
| 3 | **Area** | `docs/areas/<area>.md` header | `name`, `description`, `owner`, `status: active\|orphan\|retired`, `paths`, `exclude`, `docs`, `aliases`, `parent` | `just context`, `just lists`, the check |
| 4 | **POC card** | `poc/<id>-<slug>/README.md` header and sections | `task`, `state`, `appetite`, `expires`, `measure`, `code`, `promotes`; seven sections ([POC card](../../../tools/repo/docs/contracts/repo/poc.md)) | the check, the judge, `just lists` |
| 5 | **Lesson tag** | at the end of its line in a role or kind file | `(lesson-<n>; why: <IDs or note commits>; look again: YYYY-MM-DD)`; the ID unique across files. 2026-12-18: `lesson-<n>` replaces `LS-<n>` (R-20261218-35; [lesson](../../../tools/repo/docs/contracts/repo/lesson.md)) | the retro, `just lists` (the lessons list), the check |
| 6 | **Task header, more** | `records/tasks/…` | `kind`, `area`, a `## Brief` section; follow-ups as `→ D-n` or `dropped`. 2026-12-18: `kind` required, the ID `<kind>-<n>` ([task](../../../tools/repo/docs/contracts/repo/task.md), [IDs](../../../tools/repo/docs/contracts/repo/ids.md)) | every task command |
| 7 | **ADR header, more** | `docs/adr/…` | `area`; `superseded_by` agrees with the other's `amends`; IDs `adr-<n>` ([ADR](../../../tools/repo/docs/contracts/repo/adr.md)) | `just lists` (in force by area) |
| 8 | **Review verdict line** | the first line of a review note | `approve\|changes round=<n> must=<n> should=<n>`; `carried-from=<sha>` | the retro, the index |
| 9 | **Commit lines** | a land's squash message | `Check-Warnings:`, `Lesson:`, `Evidence:`, `Retro:`, `Owner-Approved:` (verified), `Renumber:` | the retro, the check |
| 10 | **Doc status, more** | a doc's status line | `living` or `historical`; `reviewed: <date>` with no new clause | the stale list |
| 11 | **Chapter** | `docs/history/<nn>-<slug>.md` | `milestone`, `from`, `to`, sections; every claim cites an ID | people, newcomers |
| 12 | **Migration** | `docs/migrations/<version>.md` | `version`, `from`, steps an agent follows, what it checks after | the `upgrade` kind |
| 13 | **Settings, more** | `docs/conventions/settings.yaml` | `adapt: {themeRepeat, chapterDays, staleAfterLands, children}`, `models`, `ownerGated`, `template: {repo, version, commit, applied}`, `core`, `context: {budgetBytes}`, `tasks.states` with `like`, the reserved letters (2026-12-18: the reserved words and the old-ID alias map, D-70; [IDs](../../../tools/repo/docs/contracts/repo/ids.md)), `places` for `docs/roles/`, `docs/workflow/kinds/`, `docs/areas/`, `poc/`, `docs/history/`, and the POC check profile by path (`profiles`, as `exceptions`) | every tool |
| 14 | **Request, more** | a request's `## R-…` section | how it was recorded: `hook` or `hand`; `Owner-Approved:` counts only `hook` | the gate (B4) |
| 15 | **Folder AGENTS.md** | `<folder>/AGENTS.md`, and its `CLAUDE.md` of one line, `@AGENTS.md` | the area it serves, its rules; no fact another file holds | agents in that folder, the check |

Schemas are named `repo-<format>.json`: `repo contracts` pairs fixtures with schemas by name across
folders, so a product's own `task.json` would clash with a bare name.

## Settled by the research, so not open in the contracts

- Lessons only from hard signals; a theme needs two tasks; at most three proposals a retro
  ([loop.md](loop.md)). These are rules of the retro, not fields.
- A task's letter comes from its kind; `R`, `S`, `Q`, `RQ`, `LS` are reserved; `L`, `D`, `B` stay for
  the IDs that have them. A wrong letter is forever, so the kinds' letters are few. 2026-12-18,
  superseded by the owner (R-20261218-35 to -41): the kind's name is the ID's word, one count across
  kinds; old letters are aliases ([IDs](../../../tools/repo/docs/contracts/repo/ids.md)).
- `reviewer:` is not a field of an area: the model lives in the role file only.

## Open inside the contracts

- Whether a kind's `paths` (the check profile for `poc/`) belongs in the kind or in the settings.
- Fields of the chapter beyond the four listed.

## The order

1 to 3 first: every other contract names a role, a kind or an area. 4 to 9 next, in parallel. 10 to 13
last: they hold the long-running part, which builds after the loop. Each contract is one task, of the
contracts role (opus), reviewed like code.
