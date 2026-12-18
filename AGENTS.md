# AGENTS.md — {{PROJECT}}

Entry point: all agents (Claude Code, Cursor, Codex), all people. `CLAUDE.md` imports it. **Nothing lives outside repo**: no personal memory, no chat history. Matters → `docs/` or `records/`, else lost.

## What this is

{{WHAT: one paragraph: what, for whom, never does what.}}
Idea, owner's words: [human_review/initialize_scope.md](human_review/initialize_scope.md); since: [records/requests/](records/requests/README.md).

**Now: {{MILESTONE}}.** {{One line; rest in [docs/status.md](docs/status.md).}}

## Start here

1. [docs/status.md](docs/status.md): generated; state, next, owner waits.
2. [records/tasks/README.md](records/tasks/README.md): board; one file per task.
3. [docs/workflow/](docs/workflow/README.md), [docs/conventions/](docs/conventions/README.md): how work is done.
4. **Role reading list:** [conventions §10](docs/conventions/context.md). Not all `docs/`. Start: `just context <ID> <role>`.
5. **Search first:** `just find "<words>"`, `just related <path or ID>`, `just symbol <name>` ([tools/repo](tools/repo/README.md)). Doc map: [docs/README.md](docs/README.md).

## Directory map

| Path | Holds | Agent write |
|---|---|---|
| `human_review/` | **Owner's folder**, `initialize_scope.md` | **read only.** Any edit (write, clean, move, rename, delete) needs owner permission, each time |
| `docs/` | Status (generated), principles, architecture, roadmap, conventions, workflow; `adr/`, `design/`, `reference/`; `contracts/`, `spec/` once first exists | read-write; ADRs start `proposed` |
| `records/` | One file per record; folder `README.md` generated ([records/](records/README.md)) | `just`: `request`, `ask`, `answer`, `task`, `done`, `session`, `lists` |
| `records/requests/` | Owner's messages, word for word; file per session, `YYYY/MM/` | hook appends; never reword |
| `records/questions/` | File per question to owner | `just ask`, `just answer` |
| `records/tasks/` | File per task, `<id>-<slug>.md`, in folder its ID names (`d/0-999/0-99/`); board, milestone lists, done lists by day, range maps generated | `just task`, header state, `just done`; file never moves |
| `records/requirements/` | One file per requirement by area, `rq-<n>-<slug>.md`: state, `## Now`, append-only `## History`; lists by area generated | `just want`, `change`, `drop`; `just req`, `reqs` read |
| `records/sessions/` | Folder a month, file per session; `## Now` feeds `docs/status.md` | `just session`; keep Now |
| `contracts/` | `schemas/` (JSON Schema), `fixtures/` (valid, and `<schema>.invalid[.<case>].json`), an OpenAPI file; created with the first contract, its doc in `docs/contracts/` first ([workflow §4](docs/workflow/checks-and-done.md#4-changing-a-contract)); `repo contracts` checks it | code |
| `tools/` | [repo/](tools/repo/README.md): agents' layer over folders, checks | code |
| `.github/workflows/` | [check.yml](.github/workflows/check.yml): `just check` each push, pull request; read-only, no secrets, actions pinned by commit | code, review agent's word |
| `.cargo/` | Build settings for every Rust build: the machine-wide compile gate, debug info ([.cargo](.cargo/README.md)) | code |
| {{CODE FOLDERS}} | {{e.g. `packages/`, `apps/`: created with first code; job, imports in [code structure](docs/design/code-structure.md)}} | code |

## Where truth lives

| Fact | Source |
|---|---|
| Hard rules | [principles.md](docs/principles.md) |
| Parts | [docs/architecture.md](docs/architecture.md) |
| Code placement, imports | [docs/design/code-structure.md](docs/design/code-structure.md) |
| Milestones | [docs/roadmap.md](docs/roadmap.md) |
| Tasks, state | [records/tasks/](records/tasks/README.md) |
| Owner waits | [records/questions/README.md](records/questions/README.md) |
| Decisions | [docs/adr/README.md](docs/adr/README.md) |

## Rules

1. **Principles fixed.** [principles.md](docs/principles.md), each with check. Bend one: new ADR, owner accepts first.
2. **`human_review/` read only.** Any edit, even cleaning: owner permission first, each time. Commit touching it: `Owner-Approved:` line naming request (S-10).
3. **Contracts first.** Boundary change: contract doc, schema, fixtures, code ([workflow §4](docs/workflow/checks-and-done.md#4-changing-a-contract)).
4. **No code comments**, any kind ([ADR-0003](docs/adr/0003-code-carries-no-comments.md), [conventions §3](docs/conventions/code.md)).
5. **One home per fact.** Decision: ADR (agents `proposed`; owner accepts), `just adr "<title>"`. Lists (indexes, board, log, `docs/status.md`) generated from record headers by `just lists`; never hand-edit. Meaning change: dated status line, no silent rewrite. **Concise:** aim under 100 lines, max 150; longer → folder: `README.md` (answer, map), file per part ([conventions §8](docs/conventions/docs.md)). Diagrams mermaid.
6. **Track work.** `just next [n]`: ready tasks, up to free builders. Task before work: `just task M1 "<title>"`. Close same turn: `just done D-n "<result>"`; file never moves. Session: `just session`; keep `## Now` current same turn.
7. **Ask with details.** Owner question: `just ask "<title>" < body` (body on stdin: Now, Choices, Recommendation), file in [records/questions/](records/questions/README.md): current state, choices, effect of each, recommendation.
8. **Git, GitHub.** Owner account `{{GITHUB_ACCOUNT}}`: `gh auth switch -u {{GITHUB_ACCOUNT}}` before any `gh`; check remote before push. Only `main` long-lived. Task: `just start` (branch, own worktree), `just review` (the reviewer gives its verdict, never lands), `just land` ([ADR-0010](docs/adr/0010-the-reviewer-gives-the-verdict-and-never-lands-the.md): the coordinator, in the main checkout, squashes onto `main` after an approval, green `just check`, one land at a time). Release: `just release`, tag ([workflow §10](docs/workflow/branches.md), [ADR-0006](docs/adr/0006-trunk-based-branches-releases-by-tag-records-on-main.md)). Records: main checkout only. Push, pull request, tag push: only when owner asks.
9. **Ports.** {{Ports used, and ports other projects here own, e.g. web `localhost:3767`, API `localhost:8767`.}}
10. **Indexing:** SQLite, Rust tool ([tools/repo](tools/repo/README.md)); `just find`, `just related`, `just symbol` re-index changes first. Index in `.index/`, git-ignored, never hand-edit; files are truth ([ADR-0004](docs/adr/0004-records-are-files-and-turso-indexes-them.md), the index is SQLite now, [ADR-0005](docs/adr/0005-the-index-is-sqlite-with-fts5-built-into-bun.md)).
11. **Built to last a year.** Conventions, structure, workflows name: fixed, setting (one place), how change is made.
