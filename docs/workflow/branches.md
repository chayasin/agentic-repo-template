# Branches, releases and environments

*Part of [Workflow — how work moves from an idea to `main`](README.md), §10. Decided by
[ADR-0006](../adr/0006-trunk-based-branches-releases-by-tag-records-on-main.md); its values are
`branches` and `environments` in [settings.yaml](../conventions/settings.yaml).*

## 10. Branches

**The short answer.** `main` is the only branch that lives forever. Each task gets a short branch in
its own worktree, and lands on `main` within a day as one squashed commit. A release is a tag on `main`.
An environment deploys a ref (a branch or a tag); it never has a branch of its own. Every step is a
`just` command, so nobody types the names.

| Branch or tag | Made by | From | Lands on | Lives |
|---|---|---|---|---|
| `main` | — | — | — | always green, always deployable |
| `feature/<id>-<slug>`, `fix/…`, `docs/…`, `chore/…` | `just start <ID> [type]` | `main` | `main`, squashed, by `just land` | a day at most (`maxAgeDays`) |
| `release/X.Y` | `just hotfix`, the first time `X.Y` needs a fix | the tag `vX.Y.0` | nothing: fixes land on it | while `X.Y` is in use |
| `hotfix/X.Y/<id>-<slug>` | `just hotfix <ID> X.Y` | `release/X.Y` | `release/X.Y`, then picked onto `main`, by `just land` | hours |
| tag `vX.Y.Z-rc.N` | `just release X.Y.Z-rc.N` | `main`, or `release/X.Y` for a patch | — | forever |
| tag `vX.Y.Z` | `just release X.Y.Z` | the commit the last `rc` was made from | — | forever |

There is no `develop` branch. It would hold work that is "done but not released", and a tag already
marks that line: everything on `main` after the last tag is not released yet.

## The commands

| Command | Does, and refuses |
|---|---|
| `just start <ID> [feature\|fix\|docs\|chore]` | In the main checkout, on a clean `main`: claims the open task, commits `records: <ID> claimed`, opens the branch in `../<repo>.worktrees/<id>` |
| `just review <ID> approve\|changes "<notes>"` | Notes the verdict on the branch's head commit (`refs/notes/review`); the latest replaces the last |
| `just land <ID> "<result>"` | Refuses a head without `approve` (run `just review` first; a new commit needs a new review). Rebases the branch onto its base, runs `just check`, squash-merges it as `<ID> <title>` with the record lists it changes, closes the task with the commit (the paths after the last ";" in the result that exist on `main` go into the task's `result:`, a path named but missing is reported), commits `records: <ID> done`, removes the branch and its worktree. A hotfix is then picked onto `main` (`cherry-pick -x`). Warns when the squash changes over `maxDiffLines` (400). Stops on a conflict or a red check, with `main` unchanged |
| `just release <X.Y.Z[-rc.N]>` | Tags `main` (`X.Y.0`) or `release/X.Y` (a patch), after a green check, with the tasks landed since the last release as its notes. Refuses a version that exists or comes before one released |
| `just hotfix <ID> <X.Y>` | Makes `release/X.Y` from the latest `vX.Y.Z` if needed, claims the task, opens `hotfix/X.Y/<id>-<slug>` |
| `just abandon <ID>` | In the main checkout, on a clean `main`: sets a claimed task back to `open`, commits `records: <ID> freed`; the branch and its worktree stay. For a dead agent's claim |
| `just branches` | Every local branch with its task and age; flags a name outside this convention, a branch older than a day, a branch whose task is done, a claimed task whose branch has no commit for `staleHours` (4) |

Nothing is pushed by a command. A push, a pull request and a tag's push wait for the owner
([AGENTS.md rule 8](../../AGENTS.md)). With a pull request, its squash merge on GitHub replaces
`just land`'s merge, under the same title.

## The rules the check holds (S-14)

- The checked-out branch is `main`, `release/X.Y`, or one of the patterns above, and its task exists.
- **A work branch never writes records** (`records/`, `docs/status.md`): the coordinating session
  writes them in the main checkout, which stays on `main`. So two branches never take the same ID,
  claim the same task, or clash on a generated list, and the owner's words never wait on a branch.

## Environments: what deploys where

| Environment | Deploys | When | Who approves |
|---|---|---|---|
| **dev** | `main` | each task that lands | nobody: it is always the newest |
| **uat** | a tag `vX.Y.Z-rc.N` | `just release X.Y.Z-rc.N` | nobody; testers and the owner try it there |
| **prod** | the tag `vX.Y.Z` | `just release X.Y.Z` | the owner, in CI's approval step |

**Build once.** CI builds one artifact (for example an image) per commit on `main`, named by the
commit. A tag does not build again: uat and prod run the same artifact that dev ran, so what was
tested is what ships.

```mermaid
flowchart LR
  task["feature/b-7-… (a day)"] -->|just land| main["main"]
  main -->|each landing| dev["dev"]
  main -->|just release 1.4.0-rc.1| uat["uat"]
  uat -->|accepted: just release 1.4.0| prod["prod, approved by the owner"]
  prod -.->|a bug in 1.4.0| rel["release/1.4 ← hotfix/1.4/b-9-…"]
  rel -->|1.4.1-rc.1, then 1.4.1| prod
  rel -.->|picked onto| main
```

A hotfix runs the same way on `release/1.4`: `1.4.1-rc.1` goes to uat, `1.4.1` to prod, and the fix is
already on `main`, so the next release carries it.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | One long-lived branch; a branch per task, landed squashed; releases are tags; records written on `main` only; nothing pushed without the owner | An ADR the owner accepts |
| Settings | The main branch's name, the work types, `maxAgeDays`, the worktree folder, the environments | One edit in `settings.yaml` |
| Growth | A new environment: a row in the settings and a job in CI. A new work type: one word in the settings | The change itself |
