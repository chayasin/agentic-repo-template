---
id: "tadr-6"
status: "accepted"
date: "2026-11-30"
topic: "git-review"
summary: "main is the only long-lived branch; a typed branch per task in its own worktree, landed within a day; releases are tags promoted dev → uat → prod; records are written on main only"
status_note: "asked for and approved by the owner in R-20261130-9"
amends: ["tadr-2"]
---
# tadr-6 — Trunk-based branches, releases by tag, records on main

- **Status:** accepted · **Date:** 2026-11-30, approved by the owner in
  R-20261130-9
- **Source:** the owner's messages R-20261130-1,
  R-20261130-2,
  R-20261130-3; question
  Q-1, with the
  research; task D-5

## Context

[tadr-2](tadr-2-a-branch-and-a-pull-request-per-task.md) gave each task a branch and a squash merge,
but said nothing of releases, hotfixes or environments, and records were written on task branches:
two parallel branches could take the same ID, claim the same task, and clash on every generated list.
The owner asked for a full convention (main, release, hotfix, feature, develop) with scripts, and how
it meets prod, uat and dev. The sources (Q-1) favour short-lived branches landed on one trunk for AI
agents; Gitflow's `develop` fits software that keeps several released versions alive.

## Decision

1. **`main` is the only long-lived branch**, always green. No `develop`: a tag marks what is released.
2. **A task's branch is `<type>/<id>-<slug>`** (feature, fix, docs, chore), made by `just start` in its
   own worktree from `main`, and landed within a day by `just land`: rebased, checked, squashed into
   one commit `<ID> <title>`. This amends tadr-2's branch name `<id>-<slug>`.
3. **Releases are tags**, made by `just release`: `vX.Y.Z-rc.N` goes to uat, and `vX.Y.Z` promotes the
   last candidate's commit unchanged to prod. `main` feeds dev on each landing. CI builds once per
   commit; the environments run that same build.
4. **A shipped version is fixed on `release/X.Y`**, made from its tag only when needed, through
   `hotfix/X.Y/<id>-<slug>`; `just land` lands it there and picks it onto `main`.
5. **Records are written in the main checkout, on `main`**, by the coordinating session, as
   `records: …` commits: requests, questions, task states, sessions, their lists, `docs/status.md`. A
   work branch never touches them (S-14). This is the one kind of commit made on `main` without a
   branch; the review agent's word still lands all code and docs.

## Consequences

- IDs, claims and lists cannot clash between branches, and the owner's words are on `main` at once.
- A builder never edits its task's file; it reports, and `just land` writes the result.
- Every step is a script with tests ([branch/](../../../tools/repo/src/branch/)); the convention is
  [workflow §10](../../workflow/branches.md), its values in the settings.
- A prod release needs a release candidate first, so nothing reaches prod untried on uat.
