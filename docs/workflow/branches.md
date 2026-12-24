# Branches, releases and environments

*Part of [Workflow — how work moves from an idea to `main`](README.md), §10. Decided by
[tadr-6](../adr/template/tadr-6-trunk-based-branches-releases-by-tag-records-on-main.md); its values are
`branches` and `environments` in [settings.yaml](../conventions/settings.yaml).*

## 10. Branches

**The short answer.** `main` is the only branch that lives forever. Each task gets a short branch in
its own worktree, and lands on `main` within a day as one squashed commit. A release is a tag on `main`.
An environment deploys a ref (a branch or a tag); it never has a branch of its own. Every step is a
`just` command, so nobody types the names.

| Branch or tag | Made by | From | Lands on | Lives |
|---|---|---|---|---|
| `main` | — | — | — | always green, always deployable |
| `<type>/<id>-<slug>`, `<type>` the kind file's `branchType` (`feature/…` for `feat`, `fix/…`; a `design` task `design/design-84-roles`, a `research` task `research/research-90-sources`) | `just start <ID>` | `main` | `main`, squashed, by `just land` | a day at most (`maxAgeDays`) |
| `release/X.Y` | `just hotfix`, the first time `X.Y` needs a fix | the tag `vX.Y.0` | nothing: fixes land on it | while `X.Y` is in use |
| `hotfix/X.Y/<id>-<slug>` | `just hotfix <ID> X.Y` | `release/X.Y` | `release/X.Y`, then picked onto `main`, by `just land` | hours |
| tag `vX.Y.Z-rc.N` | `just release X.Y.Z-rc.N` | `main`, or `release/X.Y` for a patch | — | forever |
| tag `vX.Y.Z` | `just release X.Y.Z` | the commit the last `rc` was made from | — | forever |

There is no `develop` branch. It would hold work that is "done but not released", and a tag already
marks that line: everything on `main` after the last tag is not released yet.

## The commands

| Command | Does, and refuses |
|---|---|
| `just flow [<knob>]` | Prints the active flow profile, or one knob ([§11](flow-profiles.md)) |
| `just start <ID>` | The branch type from the task's kind file ([kind](../../tools/repo/docs/contracts/repo/kind.md)). In the main checkout, on a clean `main`: claims the open task (not one claimed by `just task --claim`), commits `records: <ID> claimed`, opens the branch in `../<repo>.worktrees/<id>` |
| `just review <ID> approve\|changes "<notes>"` | The reviewer's only act: notes the verdict on the branch's head commit (`refs/notes/review`); the latest replaces the last. It never lands. An `approve` needs a green full `just check` when the profile's `fullCheckBeforeReview` is on |
| `just reapprove <ID> "<what the rebase changed, and why>"` | After a rebase that hit a conflict, which drops the approval (notes follow a clean rebase only). In the main checkout, by whoever lands. **What it checks:** among the commits the task's branch has had (its reflog) it looks for one with an `approve`, and compares that commit's diff from its base with the head's diff from its own base, file by file (generated lists left out). They must have the same files and mode lines, the same hunks in the same order, and each hunk the same added and removed lines **byte for byte** (indentation counts), the same function-context text from the hunk header, and the same unchanged line before and after. A neighbour whose text differs is accepted only when main changed it and by position: the old neighbour (its line in the old base) and the new one (its line in the new base) lie in the same hunk of main's own diff between the two bases, in the same file; a file's start or end matches only a hunk of main at that same end. A neighbour main inserted is accepted when the branch's lines sit at the edge of main's inserted lines, on the side where the old neighbour was: main's last added line before them, or its first after them (two tasks' dated lines kept side by side; 2026-12-19, feat-111). A binary file always refuses. **What it does not guarantee:** that the merged result is right. It cannot see a resolution that keeps the lines and is still wrong with main's new code (a renamed function, a changed signature), a line moved to another place whose neighbours read the same (identical text, in the same function), a line moved within a block main rewrote as one hunk (both neighbours lie in that same hunk of main: main changed a to d together and the line moved from after a to after c), or a change in a part of a file that no hunk touches; `just check` and the tests are what catch those. The carried note keeps the reviewer's words and gains a line with the reason and the old commit. It refuses an empty reason, a head already approved, a task with no earlier approved commit, and any difference above; then a reviewer runs `just review` again ([tadr-10](../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)) |
| `just land <ID> "<result>"` | By the coordinator, in the main checkout, never by the reviewer ([tadr-10](../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)). **Waits its turn** (up to `landWaitMinutes`, 60) while another land runs: lands go one at a time, each rebasing onto what the last landed. Refuses a head without `approve` (run `just review` first; a new commit needs a new review; after a conflict-only rebase, `just reapprove`). Rebases the branch onto its base, runs `just check changed <base>`, or the full `just check` when the profile's `rustAtLand` is `always` ([§11](flow-profiles.md)), squash-merges it as `<ID> <title>` with the record lists it changes and the task closed in the same commit (the paths after the last ";" in the result that exist on `main` go into the task's `result:`, a path named but missing is reported; the commit is found by its `Task:` line), removes the branch and its worktree. A hotfix lands on its release branch, is picked onto `main` (`cherry-pick -x`), and then closes the task, citing both commits, in `records: <ID> done`. Stops on a conflict or a red check, with `main` unchanged. **`main` moving during the check does not refuse it when only records moved it** (the record folders and the generated lists, none of them a path the branch changed; `records/upstream/` is not a record folder): the squash is made on the new `main`; a code commit, or a records commit on a path the branch changed, still refuses ("land it again"). The records lock is held only for the squash and the hotfix pick and close, so `just request` and `just task` work during the check |
| `just release <X.Y.Z[-rc.N]>` | Tags `main` (`X.Y.0`) or `release/X.Y` (a patch), after a green check, with the tasks landed since the last release as its notes. Refuses a version that exists or comes before one released |
| `just hotfix <ID> <X.Y>` | Makes `release/X.Y` from the latest `vX.Y.Z` if needed, claims the task, opens `hotfix/X.Y/<id>-<slug>` |
| `just abandon <ID>` | In the main checkout, on a clean `main`: sets a claimed task back to `open` (its `started` cleared), commits `records: <ID> freed`; the branch and its worktree stay. For a dead agent's claim |
| `just branches` | Every local branch with its task and age, `approved` when its head has an approval and is not yet landed (the generated `docs/status.md` never shows it: it reads committed files only); flags a name outside this convention, a branch older than a day, a branch whose task is done, a claimed task whose branch has no commit for `staleHours` (4) |

Nothing is pushed by a command. A push, a pull request and a tag's push wait for the owner
([AGENTS.md rule 8](../../AGENTS.md)). With a pull request, its squash merge on GitHub replaces
`just land`'s merge, under the same title.

## The rules the check holds (S-14)

- The checked-out branch is `main`, `release/X.Y`, or one of the patterns above, and its task exists;
  a miss warns (2026-12-19, design-83, the checks diet).
- **A work branch never writes records**, nor any branch outside the convention; this fails (`records/`, `docs/status.md`): the coordinating session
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

## Publishing the template

This repo is the template. A copy goes to the public template repo by hand, only when the owner asks.
*2026-12-23, docs-128: the whole copy is made fresh by [publish.sh](../../tools/publish.sh); a diff is
no longer applied.* After the land, in the main checkout, with a clean clone of the public repo (to try
it, an empty folder after `git init -b main`):

```sh
sh tools/publish.sh ../<public clone>
```

It runs only on `main`. It makes and checks the copy apart, then replaces the clone's tree: a stop before
that leaves the clone as it was. (2026-12-23, fix-129.)

Read the staged diff, commit it there with an `Owner-Approved:` line, and run `just check`: it must
give 0 failures. Push on the owner's word.

**Its versions.** *2026-12-24, design-95.* Before the copy, a new version at the top of
[template-changelog.md](../reference/template-changelog.md); after the public commit,
`git tag -a vX.Y.Z` there by hand, with that entry as its message. Not `just release`: it lists landed
tasks, and the copy holds none. The version and the tag's push are the owner's. Each
release tag has its migration, `docs/migrations/<X.Y.Z>.md` (tadr-12); v0.2.0 is the exception:
upgrades are out of scope (msg-20261222-19).

**What the copy is**

- **Left out:** this repo's own work: `records/`, `poc/`, the body of `docs/status.md`; and the tool's
  examples and cases, `tools/repo/contracts/*.example.json` and `*.cases.tsv`: they test the tool's
  schemas, which a project never changes. The schemas and `tools/repo/docs/contracts/` ship.
- **The starter `records/`:** `README.md` (no `upstream/` row); the `README.md` of `tasks/`,
  `questions/`, `requests/`, `sessions/`; `tasks/m1-design.md`, `m2-first-version.md`, `later.md`; the
  open tasks design-1 to design-3 (no `parent`, no `from`); and `docs/status.md`. `just lists` empties
  their tables and fills them; links to `done/` become plain until a task is done. It is committed in
  the public repo, and a project made from it writes its own records there.
- **Lessons** keep their line and lose the tag: its `why:` names tasks the copy does not hold (S-22).
- **Links** to a dated record, other than design-1 to design-3, fail there: name its ID in plain text.

**Only in the public repo** (as of 800733d)

| What | What the script does |
|---|---|
| `LICENSE` | Keeps the file; adds it to `rootFiles.names` and `names.allowedUpper` in the copy's settings |
| `README.md` above "Starting a project from this template" (title, intro, `gh` command, "What you get", "Needs") | Takes it from the clone |
| `README.md` step 1, with `--template <the public repo>` | Takes it from the clone |
| The closing line of those steps; `repo regroup`'s row without a task ID | Now the same here |
| ADRs saying "carried from the template", docs without this repo's task IDs and request citations | Not redone: the copy keeps IDs as plain text |

**Never published.** The script stops when the copy holds a match of the expression on the
`**Never published:**` line of `records/upstream/README.md` on `main`, in a file or a path, and when
that line is missing, empty or invalid. In the copy, tadr-10's source line names no project.

In the copy, `repo contracts` builds the schemas and checks the settings; the tool's tests that read
the examples skip, and the link check (S-6) passes links to them, from
`tools/repo/contracts/README.md` and `tools/repo/docs/contracts/`, while the copy holds no example at
all.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | One long-lived branch; a branch per task, landed squashed; releases are tags; records written on `main` only; nothing pushed without the owner | An ADR the owner accepts |
| Settings | The main branch's name, the work types, `maxAgeDays`, the worktree folder, the environments | One edit in `settings.yaml` |
| Growth | A new environment: a row in the settings and a job in CI. A new work type: one word in the settings | The change itself |
