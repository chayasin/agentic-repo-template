---
id: "tadr-14"
status: "accepted"
date: "2026-12-18"
topic: "git-review"
summary: "A small docs fix may be made on main by the coordinator, and a land closes its task in its own commit"
status_note: "taken by the owner in R-20261218-55, with D-66 landed"
amends: ["tadr-2"]
---
# tadr-14 — A small docs fix may be made on main by the coordinator, and a land closes its task in its own commit

- **Status:** accepted · **Date:** 2026-12-18, accepted by the owner in R-20261218-55
- **Source:** [R-20261218-26](../../../records/requests/README.md): the flow is too slow; D-66.

## Context

[tadr-2](tadr-2-a-branch-and-a-pull-request-per-task.md) says each task is one squash commit that the
task cites (point 2), and that nobody commits to `main` directly (point 3), as amended by
[tadr-10](tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md). Measured on 2026-12-18, a docs
task took 20 to 25 minutes and made about 45 `records:` commits in 65, mostly steps around the work.

## Decision

1. **A land closes its task in its own commit.** The squash commit carries the task's result line, so
   the task cites no hash: the commit is found by its `Task: <ID>` line and its `<ID> <title>` subject.
   A hotfix, picked onto `main` after it lands on its release line, still closes in
   `records: <ID> done` and cites both commits. This amends point 2.
2. **A quick path for a small docs fix.** The coordinator, in the main checkout, may commit one small
   docs fix straight to `main` with `just commit`, as a task opened and done in one commit
   (`just task … --done`), with no worktree and no review. Limits, all required: one doc, text only; no
   contract, code, check, hook, principle, accepted ADR or settings file; nothing owner-gated; at most
   `quickPathMaxLines` lines (`flow.profiles` in settings.yaml). The checks still run in the commit
   hook. This amends point 3 for that case only.
3. The profile that sets `quickPath: true` is the owner's choice; every profile has it `false` until
   this ADR is accepted.

## Consequences

- A small fix costs two commits (the task, the fix) instead of a branch, a review and a land.
- A mistake in a quick-path fix is not read by a second agent; the limits keep it to what a check
  catches or a reader sees at once. The owner may turn it off with `quickPath: false`.
- Until accepted, the quick path stays written in [workflow §7](../../workflow/changing-docs-and-tree.md)
  and is not used.
