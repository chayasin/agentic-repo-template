---
id: "tadr-10"
status: "accepted"
date: "2026-12-18"
topic: "git-review"
summary: "The reviewer gives the verdict and never lands; the coordinator lands, one land at a time"
status_note: "asked for and accepted by the owner in R-20261218-1"
amends: ["tadr-2"]
---
# tadr-10 — The reviewer gives the verdict and never lands; the coordinator lands, one land at a time

- **Status:** accepted · **Date:** 2026-12-18, accepted by the owner in
  R-20261218-1, answering
  "Accept: reviewer judges, coordinator lands"
- **Source:** the report from a project made from the template, rows 6 and 7; task
  D-54

## Context

[tadr-2](tadr-2-a-branch-and-a-pull-request-per-task.md) point 3 has the review agent review and merge.
Where reviewers also landed, each waited about 30 minutes for its turn and they raced: two lands at once
left a half-made squash on `main`.

## Decision

Amends [tadr-2](tadr-2-a-branch-and-a-pull-request-per-task.md) point 3:

1. The reviewer records its verdict with `just review <ID> approve|changes "<notes>"` and **never lands**.
2. The coordinator, in the main checkout, runs `just land <ID> "<result>"` for an approved head.
3. Lands go **one at a time**: `just land` takes its turn on a lock, waiting up to `landWaitMinutes`
   ([settings](../../conventions/settings.yaml)), and holds the records lock only for the squash and the
   `records: <ID> done` commit ([workflow §10](../../workflow/branches.md)).

The rest of tadr-2 stands.

## Consequences

- A reviewer ends when its verdict is written; nothing waits on a land.
- A land refused (a red check, a conflict, a moved `main`) is the coordinator's to handle, not the reviewer's.

## Considered

- **Reviewers keep landing, the lock stops the races.** Each reviewer would still wait for its turn,
  holding an agent open, so it was not chosen.
