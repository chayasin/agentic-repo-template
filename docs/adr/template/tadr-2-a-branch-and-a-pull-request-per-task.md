---
id: "tadr-2"
status: "accepted"
date: "2026-11-30"
topic: "git-review"
summary: "A branch and a pull request per task, squash-merged by the review agent after its review and a green check"
status_note: "carried from the template"
amends: []
---
# tadr-2 — A branch and a pull request per task

- **Status:** accepted · **Date:** 2026-11-30, carried from the template; 2026-12-18, point 3: the
  reviewer gives the verdict and does not merge, the coordinator lands, by [tadr-10](tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)

## Decision

1. Each task gets its own branch, named `<task id>-<slug>` in lowercase (`b-3-core-render`).
2. It reaches `main` by a pull request titled `<TASK ID> <what it does>`, **squash-merged**, so each
   task is one commit on `main`, and the task cites that commit.
3. Nobody commits to `main` directly. A review agent, who works as the owner and did not build it,
   reviews and merges after a green `just check`. The owner reads pull requests on GitHub when they like.
4. A stack of pull requests (a branch based on one not yet merged) is merged in order; each next one is
   rebased onto `main` first.

The steps, checks and definition of done are in [workflow/](../../workflow/README.md).

## Consequences

- `main`'s history reads as the task list. A task too large for one pull request is split into tasks.
- An agent pushes or opens a pull request only when the owner has asked ([AGENTS.md rule 8](../../../AGENTS.md)).
