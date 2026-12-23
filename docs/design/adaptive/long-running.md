# Huge, long-running projects: the structure for year five

*Part of [Phase 2](README.md), asked by the owner in R-20261218-9. Evidence:
[research/long-running](research/long-running.md). Records already scale ([folders](../folders.md)).*

## The short answer

Records hold at any size. What does not hold yet is **knowledge**: one reading list, one ADR list,
26 milestones, a past readable only as thousands of records, docs that rot unseen, and no way to take the
template's fixes. Big projects (Linux, Chromium, Kubernetes, Rust, Python, Google) answer each with an
owner, a living-vs-historical line, a cheap precise check, and steps taken one at a time.

| # | Breaks at scale | Change |
|---|---|---|
| 1 | One reading list | **Areas**, one file each, with an owner and a lifecycle; rules in the folder's AGENTS.md |
| 2 | 26 milestones, one letter each | **The letter comes from the kind**; milestones unbounded |
| 3 | Every doc kept current, or none | **Living docs** kept fresh; **historical** ones frozen at their milestone |
| 4 | Thousands of records to learn the past | **Chapters**, one per milestone or per `chapterDays` |
| 5 | Docs rot unseen | **Dead names** first, churn second |
| 6 | The template's fixes never arrive | **Upgrades** one version at a time, by migration |
| 7 | Context grows with the project | **One byte budget** for everything always loaded |

## 1. Areas

`docs/areas/<area>.md` ([contracts](contracts.md) 3): `owner`, `status: active|orphan|retired`,
`paths`, `exclude`, `docs`, `aliases`, `parent`. A path belongs to the area with the **longest matching
prefix**; an area with no `paths` is a concern (security, i18n), chosen by task, not by path. Tasks and
ADRs carry `area:`; `just context` adds the area's docs to the role's list. **An area's agent rules live
in an `AGENTS.md` in its folder** (the owner's answer, decision 6), the nearest one wins, as the
[AGENTS.md](https://agents.md/) convention reads; beside it a `CLAUDE.md` of one line, `@AGENTS.md`, since
Claude Code reads a subfolder's CLAUDE.md, not its AGENTS.md. The area file keeps the facts (owner,
paths); the folder's AGENTS.md keeps only the rules, so no fact has two homes. Conventions §8 changes with
a dated clause. Split, merge, rename: the old name goes to `aliases`, a
retired area stays, no record is rewritten. Once a project has its first area, code in no area warns. An orphan area lists its docs as stale.

## 2. Letters from kinds

A task's ID word is its kind's name (`feat-102`, one number across kinds, [IDs](../../../tools/repo/docs/contracts/repo/ids.md)); the
milestone is a header field and milestones are unbounded. The family words (`question`, `req`, `lesson`,
`msg`, `adr`) are reserved; the old letters (`D`, `B`, `L`, `Q`, `RQ`, `LS`, `R`) are read as aliases, never
written. A thread of work across milestones is a requirement (`req-n`), and its tasks link it by `for:`.
(2026-12-19, docs-103: this replaces the letters this section first drew.)

## 3. Living and historical

As Python's PEPs and Rust's RFCs: once resolved, a design is history; the current truth is kept
elsewhere. At a milestone's close its design docs become `historical`, linked from its chapter. Only
area pages, architecture, contracts and conventions are living, and only they are checked for staleness.

## 4. Chapters

`docs/history/<nn>-<slug>.md`, by the retro at a milestone's close or every `adapt.chapterDays` for one
still open: what was built, the decisions taken and superseded, the lessons kept and dropped, the
numbers. Every claim cites an ID; a reviewer checks them. Read by newcomers; never always-loaded.

## 5. Stale by evidence

On the retro's list, in order: a living doc that names a path or symbol the index no longer finds (the
measured, cheap check: a quarter of popular projects' docs name deleted code); more than
`adapt.staleAfterLands` lands on its area's paths since its `reviewed:` date; an orphan area's docs. A
review that changes no meaning sets `reviewed:` and adds no clause.

## 6. Upgrades

`template: {repo, version, commit, applied}` and `core:` in the settings. The template releases by tag
with a changelog and `docs/migrations/<version>.md`, steps an agent follows (as Nx's prompt migrations).
An `upgrade` task takes **one version at a time**, a commit per migration, a three-way merge of each core
file (base, project, new); `just check` refuses conflict markers and `.rej` files; a core file the
project deleted stays deleted; records are never rewritten. `just check` warns when the template is
behind. A project's roles, kinds and areas are its own files, so updates rarely conflict.

## 7. The budget

`context.budgetBytes` caps what is actually loaded every time: AGENTS.md, CLAUDE.md, the SessionStart
output (status.md), the role file, the task, its area page. `just check` fails over it; the status
generator caps itself. Instructions stay minimal requirements: agent-written context files cost about 20%
more for no gain.
