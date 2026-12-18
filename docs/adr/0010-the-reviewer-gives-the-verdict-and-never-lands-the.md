---
id: "ADR-0010"
status: "accepted"
date: "2026-12-18"
summary: "The reviewer gives the verdict and never lands; the coordinator lands, one land at a time"
status_note: "carried from the template"
amends: ["ADR-0002"]
---
# ADR-0010 — The reviewer gives the verdict and never lands; the coordinator lands, one land at a time

- **Status:** accepted · **Date:** 2026-12-18, carried from the template

## Context

[ADR-0002](0002-a-branch-and-a-pull-request-per-task.md) point 3 has the review agent review and merge.
Where reviewers also landed, each waited about 30 minutes for its turn and they raced: two lands at once
left a half-made squash on `main`.

## Decision

Amends [ADR-0002](0002-a-branch-and-a-pull-request-per-task.md) point 3:

1. The reviewer records its verdict with `just review <ID> approve|changes "<notes>"` and **never lands**.
2. The coordinator, in the main checkout, runs `just land <ID> "<result>"` for an approved head.
3. Lands go **one at a time**: `just land` takes its turn on a lock, waiting up to `landWaitMinutes`
   ([settings](../conventions/settings.yaml)), and holds the records lock only for the squash and the
   `records: <ID> done` commit ([workflow §10](../workflow/branches.md)).

The rest of ADR-0002 stands.

## Consequences

- A reviewer ends when its verdict is written; nothing waits on a land.
- A land refused (a red check, a conflict, a moved `main`) is the coordinator's to handle, not the reviewer's.

## Considered

- **Reviewers keep landing, the lock stops the races.** Each reviewer would still wait for its turn,
  holding an agent open, so it was not chosen.
