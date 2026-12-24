# The settings: what Phase 2 adds

*Part of [the settings contract](README.md). All optional: a block absent means its feature is off or
at its default, so today's file stays valid. Each lands with the build step that reads it
([build](../../../../../../docs/design/adaptive/build.md)); the example `repo-settings.example.json` holds every one.*

## Blocks

| Block | Fields: type | Absent | Read by, built in |
|---|---|---|---|
| `adrs` | `topics`: map, `name` → one line, one or more; `templateCommit`: full commit, optional | no topic is allowed, so `just adr` refuses | design-127: `just adr`, S-5, the ADR index ([ADR](../adr.md)) |
| `adapt` | `themeRepeat`: integer, 2 or more, default 2; `chapterDays`: count; `staleAfterLands`: count; `living`: `path` list; `children`: list of `{ name, repo }` | no retro by theme repeat beyond the default; chapters at a milestone's close only; no churn rule (dead names still count); only area pages and folder `AGENTS.md` files living; no child repos | the retro, "Retro due", the stale list ([loop](../../../../../../docs/design/adaptive/loop.md), [long-running](../../../../../../docs/design/adaptive/long-running.md)); B6, B8: `just stale`, built |
| `models` | `names`: model names, one or more, never `inherit` | any lower-case name passes | a role's `model`, the flow knobs `reviewHigh`, `reviewLow`; B2 |
| `ownerGated` | `paths`: `path` list; `fields`: list of `{ path, field, value }` | no gate beyond `ownerPaths` (S-10) | B4: a commit that changes a gated path, or sets `field` to `value` in a file under `path`, needs `Owner-Approved:` naming a hook-recorded message whose words are the owner's, not empty and not an agent's or system text ([request](../request.md#the-section)) |
| `template` | `repo`, `version` (`X.Y.Z`), `commit` (full), `applied` (`date`); all required | the project does not track a template | the upgrade, "template behind" ([migration](../migration.md)); B8: S-29, built, a sibling folder `../<name>` only (a check never fetches) |
| `core` | `paths`: `path` list | no file is the template's | the upgrade's three-way merge; a migration's `files` |
| `context` | `budgetBytes`: integer, 1024 or more | no budget check | B8: `just check` fails when the always-loaded bytes pass it (S-28, built) |
| `ids` | `reserved`: words, 2 to 12 characters; `aliases`: map, `R`, `Q`, `RQ`, `LS` or `ADR` → word | no reserved words; no old IDs read | D-70: the ID parser, the kinds check |
| `checkProfiles` | `profiles`: map, `name` → `{ paths, off, reason }` | every check runs everywhere | B5: under a profile's `paths` (folders, one or more), the checks in `off` do not run; built 2026-12-19, design-87, with `places.pocs` |

`repo` is an `https://` or `git@` URL, `owner/name`, or a sibling folder `../<name>`, one name, not `.` or `..`. `children` names
the repos whose hard signals the template's own retro reads.

**`ownerGated` today, in the plan's words** ([self-change](../../../../../../docs/design/adaptive/self-change.md)):
`docs/principles.md`, `docs/conventions/settings.yaml`, the self-change doc, `docs/workflow/kinds/`, and
what enforces the gate: `tools/repo/src/check/`, `tools/repo/hooks/`, `.claude/settings.json`,
`.github/workflows/`, `justfile`; and `{ path: docs/adr/, field: status, value: accepted }`.
2026-12-19, design-86: built (S-26) with that list; the list on `main` judges a branch, so a branch's
own change to it takes effect once it lands.
2026-12-24, fix-136: the `ownerGated` row states the words test.

## Fields added to blocks

| Field | Type | Meaning |
|---|---|---|
| `places.roles`, `kinds`, `areas`, `pocs`, `history`, `migrations` | folder | `docs/roles/`, `docs/workflow/kinds/`, `docs/areas/`, `poc/`, `docs/history/`, `docs/migrations/`; each gives `files.kind` in the index (`role`, `task-kind`, `area`, `poc`, `chapter`, `migration`) |
| `tasks.states` items | a state word, or `{ name, like }` | `like` is one of the five core states; `name` is not one of them. Every tool asks "is it like `blocked`?", never the literal ([registries](../../../../../../docs/design/adaptive/registries.md)) |

## Decided here

- **`checkProfiles`, not `profiles`.** The plan's row 13 names the POC's path profile `profiles`, as
  `exceptions`. D-66 since gave `flow.profiles` its meaning; one word for two things would mislead. It
  is a map by name, not a list, so each profile's `paths` and `off` index as plain lists.
- **Reserved IDs are words** (the owner, R-20261218-35 to -38, through D-70): `msg`, `question`, `req`,
  `lesson`, `adr`, words of two to twelve characters, as a kind's name is. `aliases` maps only the
  families whose number carries over, `Q`, `RQ`, `LS`, `R`, `ADR`, read and never written. A task's
  old ID is its own `alias` field, not a settings line ([IDs](../ids.md)). `S-<n>` are checks, not records.
- **`models` is a list of names**, the block shape `skippedFolders` has. A model's mapping to a tool's
  model ID is the tool's own setting, not this file's.
- **`ownerGated.fields`** carries "an ADR's `status: accepted`", the one gate that is not a path.
- **No invented numbers.** Only `themeRepeat` has a default (2, the loop's own number); the others
  are off until a project sets them.

## Not here

- D-70's `kind` registry fields (a kind's word and its count) are the kind contract's, not the settings'.
- A milestone's group, `goal`: goals are tasks with children (D-67), never a settings line.
