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
| `just review <ID> approve\|changes "<notes>"` | The reviewer's only act: notes the verdict on the branch's head commit (`refs/notes/review`); the latest replaces the last. It never lands |
| `just reapprove <ID> "<what the rebase changed, and why>"` | After a rebase that hit a conflict, which drops the approval (notes follow a clean rebase only). In the main checkout, by whoever lands. **What it checks:** among the commits the task's branch has had (its reflog) it looks for one with an `approve`, and compares that commit's diff from its base with the head's diff from its own base, file by file (generated lists left out). They must have the same files and mode lines, the same hunks in the same order, and each hunk the same added and removed lines **byte for byte** (indentation counts), the same function-context text from the hunk header, and the same unchanged line before and after. A neighbour whose text differs is accepted only when main changed it and by position: the old neighbour (its line in the old base) and the new one (its line in the new base) lie in the same hunk of main's own diff between the two bases, in the same file; a file's start or end matches only a hunk of main at that same end. A binary file always refuses. **What it does not guarantee:** that the merged result is right. It cannot see a resolution that keeps the lines and is still wrong with main's new code (a renamed function, a changed signature), a line moved to another place whose neighbours read the same (identical text, in the same function), a line moved within a block main rewrote as one hunk (both neighbours lie in that same hunk of main: main changed a to d together and the line moved from after a to after c), or a change in a part of a file that no hunk touches; `just check` and the tests are what catch those. The carried note keeps the reviewer's words and gains a line with the reason and the old commit. It refuses an empty reason, a head already approved, a task with no earlier approved commit, and any difference above; then a reviewer runs `just review` again ([ADR-0010](../adr/0010-the-reviewer-gives-the-verdict-and-never-lands-the.md)) |
| `just land <ID> "<result>"` | By the coordinator, in the main checkout, never by the reviewer ([ADR-0010](../adr/0010-the-reviewer-gives-the-verdict-and-never-lands-the.md)). **Waits its turn** (up to `landWaitMinutes`, 60) while another land runs: lands go one at a time, each rebasing onto what the last landed. Refuses a head without `approve` (run `just review` first; a new commit needs a new review; after a conflict-only rebase, `just reapprove`). Rebases the branch onto its base, runs `just check`, squash-merges it as `<ID> <title>` with the record lists it changes, closes the task with the commit (the paths after the last ";" in the result that exist on `main` go into the task's `result:`, a path named but missing is reported), commits `records: <ID> done`, removes the branch and its worktree. A hotfix is then picked onto `main` (`cherry-pick -x`). Warns when the squash changes over `maxDiffLines` (400). Stops on a conflict or a red check, with `main` unchanged. **`main` moving during the check does not refuse it when only records moved it** (the record folders and the generated lists, none of them a path the branch changed; `records/upstream/` is not a record folder): the squash is made on the new `main`; a code commit, or a records commit on a path the branch changed, still refuses ("land it again"). The records lock is held only for the squash, the hotfix pick and the `records: <ID> done` commit, so `just request` and `just task` work during the check |
| `just release <X.Y.Z[-rc.N]>` | Tags `main` (`X.Y.0`) or `release/X.Y` (a patch), after a green check, with the tasks landed since the last release as its notes. Refuses a version that exists or comes before one released |
| `just hotfix <ID> <X.Y>` | Makes `release/X.Y` from the latest `vX.Y.Z` if needed, claims the task, opens `hotfix/X.Y/<id>-<slug>` |
| `just abandon <ID>` | In the main checkout, on a clean `main`: sets a claimed task back to `open`, commits `records: <ID> freed`; the branch and its worktree stay. For a dead agent's claim |
| `just branches` | Every local branch with its task and age, `approved` when its head has an approval and is not yet landed (the generated `docs/status.md` never shows it: it reads committed files only); flags a name outside this convention, a branch older than a day, a branch whose task is done, a claimed task whose branch has no commit for `staleHours` (4) |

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
