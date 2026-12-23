---
id: "tadr-12"
status: "accepted"
date: "2026-12-18"
topic: "how-it-works"
summary: "A structure for huge, long-running projects"
status_note: "taken by the owner in msg-20261219-4"
amends: []
---
# tadr-12 — A structure for huge, long-running projects

- **Status:** accepted · **Date:** 2026-12-18; 2026-12-19, design-78: revised to the contracts
  ([repo formats](../../../tools/repo/docs/contracts/repo/README.md)); **point 2 overturned** by the owner's ID rule
  (msg-20261218-35 to msg-20261218-42; [IDs](../../../tools/repo/docs/contracts/repo/ids.md), [tadr-15](tadr-15-records-are-filed-by-the-day-they-opened-ids-are-kind-words.md)): no letter per kind, and
  old IDs are rewritten once, kept as aliases; the rest refined, not changed; 2026-12-19, docs-106:
  accepted by the owner in msg-20261219-4
- **Source:** the owner, R-20261218-3 to R-20261218-6 and R-20261218-9; task D-57; design [adaptive](../../design/adaptive/README.md); research [reference/adaptive](../../reference/adaptive/README.md). Research: [research](../../design/adaptive/research/README.md) (D-58, D-59); revised by D-60 and design-78.

## Context

Records already scale (tadr-9). Knowledge does not: one reading list for the whole product, a
milestone limit of 26 (one ID letter each), the past readable only as thousands of records, docs that go
out of date silently, and no way for a project to take the template's later fixes.

## Decision

As [long-running](../../design/adaptive/long-running.md) sets out; each format is its contract's
([repo formats](../../../tools/repo/docs/contracts/repo/README.md)), not repeated here:

1. **Areas**, one file each, `docs/areas/<name>.md` ([area](../../../tools/repo/docs/contracts/repo/area.md)): an owner, a
   status, the path prefixes it covers; a path goes to its longest
   matching prefix; an area with no paths is a concern, chosen by task. A task or ADR names its area in
   `area:`. An area's agent rules live in an `AGENTS.md` in its folder, rules only, with a `CLAUDE.md`
   of one line, `@AGENTS.md` ([folder AGENTS.md](../../../tools/repo/docs/contracts/repo/folder-agents.md); the owner,
   2026-12-18 interview); conventions §8 changes.
2. **IDs** (overturned, 2026-12-19, see the status line): ~~a task's letter comes from its kind; existing
   IDs do not change~~. Now: a task's ID word is its kind's name, `feat-71`, one count across kinds;
   old IDs are read as aliases, a task's in its `alias` field ([IDs](../../../tools/repo/docs/contracts/repo/ids.md),
   tadr-15). Milestones are unbounded, as decided.
3. **Living and historical docs**: a doc's status line says `living` (the default) or `historical`
   ([doc status](../../../tools/repo/docs/contracts/repo/doc-status.md)); a milestone's design docs freeze when its chapter
   lists them in `frozen`; only living docs are kept fresh. Area pages, architecture, contracts and
   conventions never freeze.
4. **Chapters**: `docs/history/<nn>-<slug>.md` ([chapter](../../../tools/repo/docs/contracts/repo/chapter.md)), written by the
   retro at a milestone's close, or every `adapt.chapterDays` for one still open; every item cites an ID.
5. **Stale by evidence**: dead names first, then lands since the status line's `reviewed <date>`
   (`adapt.staleAfterLands`); a historical doc is never stale.
6. **Upgrades one version at a time**: the project's settings record `template` (repo, version, commit,
   applied) and `core.paths` ([settings](../../../tools/repo/docs/contracts/repo/settings/planned.md)); a migration per
   release tag, `docs/migrations/<X.Y.Z>.md`, in the template's repo only
   ([migration](../../../tools/repo/docs/contracts/repo/migration.md)); an `upgrade` task applies one, merging its `files`
   three-way, and lands when its `after` gates pass.
7. **One byte budget**, `context.budgetBytes`, for everything always loaded, hook output included.

## Consequences

- A newcomer reads the status, the latest chapter and one area, at any age of the project.
- New file kinds: area, chapter, migration, a folder's `AGENTS.md`; the lessons list is generated, not
  a file. New fields: `area:` on a task and an ADR; `living`, `historical`, `reviewed` in a doc's status
  line. Built with tadr-11's registries.
