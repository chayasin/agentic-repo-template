# The settings: the blocks the file holds today

*Part of [the settings contract](README.md). Every block also has `description`, required. "Req" is
whether the block, or the field, must be there; a field's default applies when it is absent.*

## Structure and names

| Block | Fields: type | Req | Read by |
|---|---|---|---|
| `lengths` | `aim`, `limit`, `nowAim`: count; `alwaysLoaded`: `path` list, optional (over `limit` every doc fails; over `aim` only these warn, absent: every doc warns) | yes | S-4; `just lists` (the Now) |
| `skippedFolders` | `names`: file names, one or more | yes | every walk of the tree |
| `ownerPaths` | `paths`: `path` list | yes | S-10, the guard; exempt from other checks |
| `rootFiles` | `names`: file names, one or more | yes | S-1 |
| `fileLines` | `limit`, `testLimit`: count; `extensions`: lower-case words, one or more | yes | S-17 |
| `names` | `request`, `adr`, `question`, `task`, `session`: `{ pattern: <regex> }`; `kebab`: regex; `allowedUpper`: file names | yes | S-3 |
| `statuses` | `values`: lower-case words, one or more, never `living`, `historical`, `reviewed`, `version` | yes | S-5 ([doc status](../doc-status.md)) |
| `statusExempt` | `noStatus`, `noLength`: `path` lists | yes | S-5, S-4 |
| `mapHop` | `folders`: `path` list | yes | S-8 |
| `mapExempt` | `folders`: `path` list (a folder named without `/`); `under`: `path` list, default `[]` | yes | S-8 |
| `warnOnly` | `checks`: check IDs | yes | every check's fail or warn |
| `retiredWords` | `words`: list of `{ word, use, by }`, `by` a task, request or ADR ID (`taskId`, `requestId`, `adrId`); `exemptPaths`: `path` list | yes | S-13 |
| `exceptions` | `list`: list of `{ check, path, reason, until }`; `until` a `date` | yes | every check: a problem on `path` from `check` passes until `until` |

## Places and filing

| Block | Fields: type | Req | Read by |
|---|---|---|---|
| `places` | `requests`, `adrs`, `questions`, `tasks`, `requirements`, `sessions`, `reference`: folder; `status`: a `.md` path | yes | every record command, `files.kind` in the index |
| `filing` | `maxEntries`, `pageLines`: count; `maxSlug`: at least 10, default 60 | yes | S-16, record filing ([folders](../../../../../../docs/design/folders.md)) |
| `requests` | `repeatWindow`: integer, 0 or more | no; default `5` | `just request` |

## Tasks and milestones

| Field of `tasks` (req) | Type | Meaning |
|---|---|---|
| `maxBuilders` | count | How many builders work at once (`just next`) |
| `states` | list of states, each once, holding `open`, `claimed`, `blocked`, `done`, `dropped` | Today five words; [planned](planned.md) adds `{ name, like }` |
| `milestones` | list of milestones, one or more | Order is the board's order |
| `kinds` | list of `kindName`, optional | The starting kinds, a task's ID word, used while the kinds folder holds no kind file (D-99) |
| `defaultKind` | `kindName`, default `feat` | The kind `just task` gives when `--kind` is not given: the standard track (build, review, land) |
| `sectionsFrom` | `date`, optional | A task opened on or after it holds its kind's `sections` once started (S-5, [task](../task.md)); absent, none is held |

A milestone: `id`, letters, digits and hyphens (`M1`; `phase-2` after D-70); `title`, one line;
`prefix`, one or two capitals (`D`) or a lower-case word (`design`, after D-70); `list`, the generated
list's file name, `<kebab>.md`; `due`, a `date`, optional, **D-67**: `just progress` forecasts against
it. All but `due` are required today; D-70 retires `prefix` with a minor version.

## Code and branches

| Block | Fields: type | Req | Read by |
|---|---|---|---|
| `imports` | `scope`: `@<word>`; `packages`: `path`; `crates`: `path`, default `crates`; `cratePrefix`: kebab word or `""`, default `""`; `allowed`: map, part → list of parts | yes | S-12 |
| `branches` | `main`: branch name; `workTypes`: names, optional and deprecated (0.5: the kind files' `branchType` names a branch; still read as known types of old branches); `maxAgeDays`, `staleHours`: count; `landWaitMinutes`: count, default 60; `worktrees`: one word, `{repo}` stands for the repo's folder | yes | `just start`, `land`, `branches`, S-14 |
| `environments` | `list`: list of `{ name, ref, when, approval }`, `name` a `name`, the rest one line | no | people, CI later ([branches](../../../../../../docs/workflow/branches.md)) |

## The flow profiles, D-66

| Field of `flow` (req, S-18) | Type | Meaning |
|---|---|---|
| `profile` | `name` | The level in use; a key of `profiles` (the check) |
| `profiles` | map, `name` → profile, one or more | Each level, a row of knobs |

Every profile has all eight knobs, no more ([flow profiles](../../../../../../docs/workflow/flow-profiles.md)):

| Knob | Type | Read by |
|---|---|---|
| `reviewHigh`, `reviewLow` | a model name, lower-case; one of `models.names` once that exists | `just flow`, the coordinator |
| `reviewRounds` | count | `just review` |
| `secondReviewer` | boolean | the coordinator |
| `rustAtLand` | `scoped` or `always` | `just land` |
| `quickPath` | boolean; on in `fast` and `balanced`, off in `careful` (tadr-14, accepted) | the coordinator |
| `quickPathMaxLines` | integer, 0 or more | the coordinator |
| `fullCheckBeforeReview` | boolean | `just review approve` |
