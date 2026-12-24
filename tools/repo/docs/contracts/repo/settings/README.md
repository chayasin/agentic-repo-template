# Contract: the settings

*Status: draft, version 0.10, 2026-12-24, task fix-134: `adrs.aim` removed (0.9, design-127: the `adrs` block, optional; 0.8, feat-120: `lengths.alwaysLoaded` now limits the aim's
warning, not the limit's failure (0.7, design-90: `adapt.living`, `places.history` read, a
sibling `repo` one name after `../`; 0.6, design-85:
`tasks.sectionsFrom`, optional; 0.5, feat-110:
`branches.workTypes` optional and deprecated; 0.4, design-83: `lengths.alwaysLoaded`, optional; 0.3,
feat-105: `branches.maxDiffLines` removed; 0.2, feat-104; 0.1, 2026-12-18, D-76)). Contract 13 of the
[Phase 2 plan](../../../../../../docs/design/adaptive/contracts.md); the values' meaning:
[conventions §8](../../../../../../docs/conventions/docs.md), [flow profiles](../../../../../../docs/workflow/flow-profiles.md).
Shared rules: [README](../README.md). Schema:
[repo-settings.json](../../../../contracts/repo-settings.json).*

## The short answer

`docs/conventions/settings.yaml` is one YAML file, read whole by every tool. This contract types all of
it: the blocks it holds today, D-66's `flow` and D-67's milestone `due` among them, and the blocks
Phase 2 adds. **The file itself is checked**: `repo contracts`, on every `just check`, reads it as JSON
and validates it against the schema, so the settings and their contract cannot drift. A block added
without its contract fails at once.

| | |
|---|---|
| Written by | Agents, by a task; every line is Tier 1, waiting on the owner ([self-change](../../../../../../docs/design/adaptive/self-change.md)), and the file is owner-gated once B4 builds `ownerGated`. A changed value adds a dated clause to the doc that says what it means |
| Read by | Every `repo` command (`Settings::read`); the structure check; `just flow`; the index (B2), by the views |
| Place | `docs/conventions/settings.yaml`, one file; the path is fixed in the tool (`SETTINGS_PATH`) |

## The parts

| Part | What |
|---|---|
| [today.md](today.md) | The blocks the file holds today, each field's type, default and reader |
| [planned.md](planned.md) | The blocks and fields Phase 2 adds: `adapt`, `models`, `ownerGated`, `template`, `core`, `context`, `ids`, `checkProfiles`, more `places`, `tasks.states` with `like` |
| [views.md](views.md) | How the file lands in the index, and its views |

## What the whole file obeys

- **A map of blocks.** The top level holds a `description` and blocks; each block is a map whose first
  key is `description`: its meaning, for people, in prose. Required in every block.
- **Unknown keys are invalid**, at every level (`additionalProperties: false`): a typo fails, and a new
  key is a contract change first ([workflow §4](../../../../../../docs/workflow/checks-and-done.md)), a minor version.
- **Required blocks** are those the tool cannot run without, and `flow` (S-18). The rest are optional:
  absent means the feature is off, or its default, as each part says.
- **Shared types** from `repo-common.json` ([README](../README.md)): `path` (a folder ends with `/`),
  `name`, `date`, `commit`. A check ID is `S-<n>`. A one-line text has no newline, no edge space,
  at most 200 characters.
- **Numbers** are integers; a count is at least 1 unless its row says 0 is allowed.

## Invalid

The schema refuses (a case each in [repo-settings.cases.tsv](../../../../contracts/repo-settings.cases.tsv); the example is
`planned`, every block filled, and the accepted case `minimal` the required blocks only):

| Case | Example |
|---|---|
| `missing-tasks`, `missing-flow` | a required block absent |
| `unknown-block` | `groups:` (D-67 replaced it with `parent`) |
| `block-without-description` | `lengths:` with no `description` |
| `core-state-missing` | `states: [open, claimed, blocked, done]` |
| `like-not-core`, `like-renames-core` | `{ name: waiting-uat, like: review }`; `{ name: done, like: open }` |
| `due-not-iso`, `sections-from-not-a-date` | `due: 31/01/2027`; `sectionsFrom: 20/12/2026` |
| `status-named-living` | `living` in `statuses.values` ([doc status](../doc-status.md)) |
| `place-not-folder` | `places.roles: docs/roles` |
| `always-loaded-absolute` | `lengths.alwaysLoaded: [/AGENTS.md]` |
| `exception-without-reason` | an exception with `check`, `path`, `until` only |
| `flow-knob-unknown`, `flow-knob-missing`, `rust-at-land-unknown` | `speed: high`; no `reviewRounds`; `rustAtLand: sometimes` |
| `model-inherit` | `inherit` in `models.names`: a role's word, not a model |
| `theme-repeat-one`, `budget-too-small`, `living-absolute` | `themeRepeat: 1`; `budgetBytes: 100`; `living: [/docs/]` |
| `template-short-commit`, `template-version-two-parts`, `template-repo-nested`, `template-repo-parent` | `commit: 0123456`; `version: "0.2"`; `repo: ../a/b`; `repo: ../..` |
| `reserved-word-letter`, `reserved-word-one-letter` | `Q`; `q` in `ids.reserved` |
| `alias-task-letter` | `D: design` in `ids.aliases`: a task's old ID is its `alias` field ([IDs](../ids.md)) |
| `check-profile-no-off`, `check-profile-file-path` | `off: []`; `paths: [poc]` |
| `adr-topic-not-kebab`, `adr-template-short-commit` | a key `Git Review` in `adrs.topics`; `templateCommit: ee53b97` |
| `adr-aim-gone` | `aim: 60` under `adrs`, removed in 0.10 |

The check refuses what one value cannot show (S-18 and its later rules): `flow.profile` not a key of
`flow.profiles`; a flow model, or a role's `model`, not in `models.names` once that block exists;
`lengths.aim` over `limit`; a milestone `id`, `prefix` or `list` used twice; two places with one path;
`template.version` with no migration in the template; an `ownerGated` or `core` path that does not
exist; a `checkProfiles` rule that is not a check; an `ids.reserved` word that a kind file takes.

## Valid today

The file at this commit validates, unchanged. Where today's tool is looser than this contract, the
contract is the rule: every block's `description` is required, and an exception's `reason` is required
(the tool skips it; [structure check](../../../../../../docs/design/structure-check/README.md) asks for it).

## Changes

- 0.1, 2026-12-18, D-76: first draft; the whole file typed, `flow` (D-66) and `due` (D-67) included;
  the planned blocks; `repo contracts` validates the live file; `checkProfiles` named apart from
  `flow.profiles`; reserved IDs are words (D-70).
- 0.1, 2026-12-19, D-76 review: aliases for record families only, task letters left to [IDs](../ids.md);
  reserved words two characters or more; `decision` by the shared IDs.
- 0.2, 2026-12-19, feat-104: `branches.maxDiffLines` optional and deprecated, its land warning gone;
  kept while `main`'s tool still requires it, removed by a later task.
- 0.3, 2026-12-19, feat-105: `branches.maxDiffLines` removed; a file that still sets it is invalid
  (breaking, a draft's minor bump, [workflow §4](../../../../../../docs/workflow/checks-and-done.md) point 5).
- 0.4, 2026-12-19, design-83: `lengths.alwaysLoaded`, a `path` list, optional; absent, every doc over the
  limit fails, as before, so `main`'s tool reads the file unchanged.
- 0.5, 2026-12-19, feat-110: `branches.workTypes` optional and deprecated: `just start` takes the branch
  type from the task's kind file ([kind](../kind.md)). The file keeps it while `main`'s tool requires it;
  a later task removes it, as feat-105 did `maxDiffLines`.
- 0.6, 2026-12-19, design-85: `tasks.sectionsFrom`, a `date`, optional: the day from which a new task
  holds its kind's sections (the owner, msg-20261219-23); `main`'s tool ignores it, so it lands in one.
- 0.7, 2026-12-19, design-90: `adapt.living`, a `path` list, optional: the living docs besides area pages
  and folder `AGENTS.md` files; `main`'s tool ignores it. B8 reads `adapt`, `context`, `template`, `places.history`.
  A sibling `repo` is `../<name>`, one name, not `.` or `..` (breaking for `../a/b`, none written).
- 0.8, 2026-12-22, feat-120: meaning of `lengths.alwaysLoaded` changed, shape unchanged: over `aim` only
  these paths warn (absent: every doc warns); over `limit` every doc fails (breaking for a tree with a
  doc over the limit outside them; the owner, msg-20261222-2).
- 0.9, 2026-12-22, design-127: `adrs`, optional: `templateCommit`, `aim`, `topics` ([ADR](../adr.md));
  `ids.reserved` gains `tadr`; `names.adr` takes the flat names.
- 0.10, 2026-12-24, fix-134: `adrs.aim` removed; a file that still sets it is invalid: delete the line
  (breaking, a draft's minor bump; the owner, msg-20261224-18).
