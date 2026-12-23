# The loop: a retro reads the history and proposes changes

*Part of [Phase 2](README.md). Who may adopt what: [self-change.md](self-change.md). Evidence:
[loop-evidence](research/loop-evidence.md), [the retro by hand](research/retro-poc.md).*

## The short answer

The D-50 to D-56 round was this loop by hand. The loop automates its first and last steps (finding
the lesson, pruning it) and keeps the middle reviewed and gated. The research sets its rules: lessons
come **only from hard signals**, they are **counted items**, they change files by **small deltas**,
and each is judged by **whether its own failure came back**. Adding every lesson made agents worse in
every system measured; one rewrite of a playbook cost more than having none.

## The retro

A `retro` role (opus) and a `retro` kind. It runs as a task, handed out by `just next`, when any of
(the owner's answer, decision 5):

- **a milestone group ends**: the last task of a `group:` lands, so the retro reads work on one topic;
- **a theme repeats**: one theme in `adapt.themeRepeat` changes notes (2) since the last retro; one project made
  47 lands in 4 days, and the same must-fix came three times in one day;
- **a point the coordinator planned**: when it lays out a milestone, the coordinator places retro tasks
  by its judgement of the lands' size and number, and moves them as the milestone grows. Never a fixed
  count: a milestone of 21 lands gets a retro at the 10th and the 21st, not at the 20th and again the 21st.

At a milestone's close its last group's retro also writes the chapter. `status.md` shows "Retro due"
and why. A retro with no hard signal closes as "nothing" in a few lines.

## Hard signals only

| Signal | Source |
|---|---|
| A `changes` verdict, its must-fix items | Review notes, first line structured ([contracts](contracts.md) 8) |
| A refused land, a failed check | `just land` output, `Check-Warnings:` lines |
| The owner reopens or corrects a done task | A request naming a done task |
| A revert, a fix naming a landed task | `git log` |
| A follow-up asked for again with no task | Notes; follow-ups written `→ <task ID>` or `dropped` |
| A warning every review dismisses | Notes, `Check-Warnings:` |
| The same failure in a child project | The repos listed in `adapt.children`, for the template's own retro |
| A lesson past its look-again date | The lessons list |

A session that merely went well teaches nothing. Keyword counts mislead (the POC: "length" matched 26
notes, one was a length defect): **a script counts, the model reads and names the themes.**

## From theme to proposal

1. A theme needs **two distinct tasks**; one is a candidate in the report.
2. Each proposal names its evidence (task IDs, note commits), its tier, the exact change, and the metric.
3. **At most three proposals**, and at least one is a removal or "nothing to remove".
4. **Escalation**: a lesson whose failure recurs in two later tasks becomes a proposed check, never
   stronger words. A check whose warnings reviews dismiss in three notes is proposed for relaxing.
5. The retro builds and reviews none of its proposals: a builder writes them, another agent reviews.

## Lessons as items

A lesson lives on its own line, in its role or kind file, with a tag ([contracts](contracts.md) 5):
`- A test reads no wall clock or run date. (lesson-4; why: B-31, D-50; look again: 2027-03-31)`
(2026-12-18: `lesson-<n>` replaces `LS-<n>`, R-20261218-35). No record kind
and no command: `just lists` gathers the tags into a list, with counts from the history: `recurred`
after it was added, `cited` in review notes. **Removed** when past its look-again date, never cited and never recurred. The always-loaded files keep their length limit, so a full role
file trades a line for a line.

## The metric

Per lesson: did its own theme come back in the next 20 reviewed tasks. Not the bounce rate: one bounce
is the normal rhythm (median one in both repos with notes), it moves ±20 points by chance over 20 lands,
and loosening the reviewer lowers it. Trend only, in the retro's report: tasks with two or more changes,
rounds per land, owner reopens and post-land fixes, not-useful rate per check, always-loaded size.

## High stakes: replay

For a change to the review, coordinator or retro role, or a Tier 1 change: 5 to 10 past bounced tasks
re-run from their base commit with later history unreachable, two or three trials each, judged by
`just check` and the reviewer. Brief lines need no replay; recurrence judges them.

## What it costs

An opus read of the notes since the last retro (about 130 notes for a whole history in the POC). The
POC found ten proposals worth having in three repos' notes, six with evidence from more than one repo
or a repeat, none yet covered.
