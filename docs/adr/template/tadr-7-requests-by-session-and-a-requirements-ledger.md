---
id: "tadr-7"
status: "accepted"
date: "2026-11-30"
topic: "records"
summary: "One request file per session, messages appended; requirements as RQ records with an append-only history; the index holds both"
status_note: "asked for and approved by the owner in R-20261130-9"
amends: ["tadr-4"]
---
# tadr-7 — Requests by session, and a requirements ledger

- **Status:** accepted · **Date:** 2026-11-30, approved by the owner in
  R-20261130-9
- **Source:** the owner's message R-20261130-2;
  the designs [requirements](../../design/requirements.md) and [folders](../../design/folders.md); tasks
  D-6,
  D-7

## Context

One file per message makes about 18,000 files a year, and lists nobody can read. A request records
what the owner said, but not what the product must do now: when the owner adds a button and later
deletes it, nothing ties the two messages together, nor to the work done and undone. The owner asked
why requirements are not kept properly in the database.

## Decision

1. **A session's messages are one file**, `records/requests/YYYY/MM/YYYY-MM-DD-<n>-<session>.md`, each
   message a section `## R-YYYYMMDD-k · HH:MM`, word for word. The file only grows (S-9: the old text
   is the start of the new). Claude Code's `UserPromptSubmit` hook appends each message.
2. **A requirement is one record**, `records/requirements/<area>/rq-<n>-<slug>.md`: its state (wanted, met,
   dropped), `## Now` (what is true today) and `## History` (append-only events, each citing a
   request). Tasks name what they serve (`for:`) and what they reverse (`undoes:`).
3. **The commands do the bookkeeping**: `just want`, `just change`, `just drop` (which drops the open
   tasks and makes an undo task for each done one), `just req`, `just reqs`.
4. **Every kind is cut so a person can browse it**: requests and sessions by year and month, tasks by
   milestone, requirements by area, questions by year; no folder past 200 entries (S-16).
5. **The files stay the truth** (tadr-4); the index builds `requirements`, `requirement_events` and
   the links to tasks and commits from them, for `just req` and `just sql`.

## Consequences

- Every change of mind is one line in one place, with the owner's words one link away, and the work
  it caused or undid.
- An agent cannot forget to undo dropped work: S-15 fails until the undo task exists.
- The one migration is cheap now: the template has a handful of request files and no requirement.
