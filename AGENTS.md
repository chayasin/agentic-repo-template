# AGENTS.md — {{PROJECT}}

Entry point: all agents (Claude Code, Cursor, Codex), all people. `CLAUDE.md` imports it. **Nothing lives outside repo**: no personal memory, no chat history. Matters → `docs/` or `records/`, else lost.

## What this is

{{WHAT: one paragraph: what, for whom, never does what.}}
Idea, owner's words: [human_review/initialize_scope.md](human_review/initialize_scope.md); since: [records/requests/](records/requests/README.md).

**Now: {{MILESTONE}}.** {{One line; rest in [docs/status.md](docs/status.md).}}

## Start here

1. [docs/status.md](docs/status.md): generated; state, next, owner waits.
2. [records/tasks/README.md](records/tasks/README.md): board; one file per task. **Status asked** (how is it going, what is left, the timeline): `just progress [ID]`, never by reading task files.
3. [docs/workflow/](docs/workflow/README.md), [docs/conventions/](docs/conventions/README.md): how work is done.
4. **Role reading list:** [conventions §10](docs/conventions/context.md). Not all `docs/`. Start: `just context <ID> <role>`.
5. **Search first:** `just find "<words>"`, `just related <path or ID>`, `just symbol <name>` ([tools/repo](tools/repo/README.md)). Doc map: [docs/README.md](docs/README.md).

## Directory map

| Path | Holds | Agent write |
|---|---|---|
| `human_review/` | **Owner's folder**, `initialize_scope.md` | **read only.** Any edit (write, clean, move, rename, delete) needs owner permission, each time |
| `docs/` | Status (generated), principles, architecture, roadmap, conventions, workflow; `adr/`, `design/`, `reference/`; `contracts/`, `spec/` once first exists | read-write; ADRs start `proposed` |
| `docs/roles/` | File per role, `<name>.md`: reads, model, brief lines ([role](tools/repo/docs/contracts/repo/role.md)); `README.md` generated; created with first role file | task; reading list, brief lines Tier 0; model downgrade, review, coordinator, retro roles Tier 1 |
| `docs/areas/` | File per area, `<name>.md`: owner, paths, docs ([area](tools/repo/docs/contracts/repo/area.md)); its rules in that folder's `AGENTS.md` ([folder AGENTS.md](tools/repo/docs/contracts/repo/folder-agents.md)); `README.md` generated; created with first area | task, Tier 1: owner accepts |
| `docs/history/` | Chapter per milestone or `adapt.chapterDays`, `<nn>-<slug>.md` ([chapter](tools/repo/docs/contracts/repo/chapter.md)); `README.md` generated; created with first chapter | retro writes; reviewed, each ID checked |
| `docs/migrations/` | File per template version, `<X.Y.Z>.md` ([migration](tools/repo/docs/contracts/repo/migration.md)); a new project may delete it | the template's release task; reviewed |
| `docs/workflow/kinds/` | One file per task kind: its steps, branch type, sections ([kind](tools/repo/docs/contracts/repo/kind.md)); its names are the task ID words | a new kind or a kind's steps: owner first (Tier 1) |
| `records/` | One file per record; folder `README.md` generated ([records/](records/README.md)) | `just`: `request`, `ask`, `answer`, `task`, `done`, `session`, `lists` |
| `records/requests/` | Owner's messages, word for word; file per session, `YYYY/MM/` | hook appends; never reword |
| `records/questions/` | File per question to owner, `YYYY/MM/question-<n>-<slug>.md` by the day asked | `just ask`, `just answer` |
| `records/tasks/` | File per task, `YYYY/MM/<id>-<slug>.md` by the day it opened (every family; find by `just find`), ID `<kind>-<n>`, e.g. `feat-102`; board, milestone lists, done lists by day generated | `just task`, header state, `just done`; file never moves |
| `records/requirements/` | One file per requirement, `YYYY/MM/req-<n>-<slug>.md`, `area` a header field: state, `## Now`, append-only `## History`; a list page per area generated | `just want`, `change`, `drop`; `just req`, `reqs` read |
| `records/sessions/` | Folder a month, file per session; `## Now` feeds `docs/status.md` | `just session`; keep Now |
| `contracts/` | Project's contracts: per schema `<name>.json`, `<name>.example.json`, `<name>.cases.tsv` ([format](tools/repo/docs/contracts/README.md)); an OpenAPI file; created with the first contract, its doc in `docs/contracts/` first ([workflow §4](docs/workflow/checks-and-done.md#4-changing-a-contract)); `repo contracts` checks it and the tool's own, `tools/repo/contracts/` | code |
| `poc/` | Research track: folder per POC, `poc/<task id>-<slug>/`, card `README.md` ([POC](tools/repo/docs/contracts/repo/poc.md)); nothing outside imports it; `README.md` generated once a card exists; created with first POC | `poc` task by its kind's steps; code removed at close |
| `tools/` | [repo/](tools/repo/README.md): agents' layer over folders, checks; `publish.sh`: the public copy ([workflow §10](docs/workflow/branches.md)) | code |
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
4. **No code comments**, any kind ([tadr-3](docs/adr/template/tadr-3-code-carries-no-comments.md), [conventions §3](docs/conventions/code.md)).
5. **One home per fact.** Decision: ADR (agents `proposed`; owner accepts), `just adr "<title>" --topic <topic>`; `tadr-n`, in `docs/adr/template/`, are the template's own. Lists (indexes, board, log, `docs/status.md`) generated from record headers by `just lists`; never hand-edit. Meaning change: own dated line per task under status line, never extend another's; no silent rewrite. **Concise:** aim under 100 lines, max 150; longer → folder: `README.md` (answer, map), file per part ([conventions §8](docs/conventions/docs.md)). Diagrams mermaid.
6. **Track work.** Tree: milestone → goal → task → steps ([headers](docs/conventions/headers.md)). `just progress [ID]`: where it stands, what is left, the timeline. `just next [n]`: ready tasks, up to free builders. Task before work: `just task M1 "<title>" --kind <kind> [--parent <goal>] --body --claim < brief`, one commit; `just parent <goal> <ID>...` moves tasks under a goal. Close same turn: `just land` closes its task; `just done <ID> "<result>"` when nothing lands; file never moves. How much checking: `just flow` ([profiles](docs/workflow/flow-profiles.md)). Session: `just session`; keep `## Now` current same turn.
7. **Ask with details.** Owner question: `just ask "<title>" < body` (body on stdin: Now, Choices, Recommendation), file in [records/questions/](records/questions/README.md): current state, choices, effect of each, recommendation.
8. **Git, GitHub.** Owner account `{{GITHUB_ACCOUNT}}`: `gh auth switch -u {{GITHUB_ACCOUNT}}` before any `gh`; check remote before push. Only `main` long-lived. Task: `just start` (branch, own worktree), `just review` (the reviewer gives its verdict, never lands), `just land` ([tadr-10](docs/adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md): the coordinator, in the main checkout, squashes onto `main` after an approval, green `just check`, one land at a time). Release: `just release`, tag ([workflow §10](docs/workflow/branches.md), [tadr-6](docs/adr/template/tadr-6-trunk-based-branches-releases-by-tag-records-on-main.md)). Records: main checkout only. Push, pull request, tag push: only when owner asks.
9. **Ports.** {{Ports used, and ports other projects here own, e.g. web `localhost:3767`, API `localhost:8767`.}}
10. **Indexing:** SQLite, Rust tool ([tools/repo](tools/repo/README.md)); `just find`, `just related`, `just symbol` re-index changes first. Index in `.index/`, git-ignored, never hand-edit; files are truth ([tadr-4](docs/adr/template/tadr-4-records-are-files-and-turso-indexes-them.md), the index is SQLite now, [tadr-5](docs/adr/template/tadr-5-the-index-is-sqlite-with-fts5-built-into-bun.md)).
11. **Built to last a year.** Conventions, structure, workflows name: fixed, setting (one place), how change is made.
