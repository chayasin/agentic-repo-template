---
id: "tadr-11"
status: "accepted"
date: "2026-12-18"
topic: "how-it-works"
summary: "The template adapts itself: a retro loop and tiered self-change, gated by the owner"
status_note: "taken by the owner in msg-20261219-4"
amends: []
---
# tadr-11 — The template adapts itself: a retro loop and tiered self-change, gated by the owner

- **Status:** accepted · **Date:** 2026-12-18; 2026-12-19, design-78: revised to the contracts
  ([repo formats](../../../tools/repo/docs/contracts/repo/README.md)); names, fields and places now theirs; a milestone group is now a goal (feat-67);
  no decision overturned; 2026-12-19, docs-106: accepted by the owner in msg-20261219-4, who chose that a
  Tier 0 change may take tadr-14's quick path, so design-78's rule against it and its amending of
  tadr-14 are removed; the two-task rule for lessons stays the retro's, not checked; 2026-12-19, feat-112:
  point 5's contracts moved under the tool, docs `tools/repo/docs/contracts/repo/`, schemas with an example
  and a cases file each in `tools/repo/contracts/` (the owner, msg-20261219-16, -17); no decision overturned
- **Source:** the owner, R-20261218-3 to R-20261218-6 and R-20261218-9; task D-57; design [adaptive](../../design/adaptive/README.md); research [reference/adaptive](../../reference/adaptive/README.md). Research: [research](../../design/adaptive/research/README.md) (D-58, D-59); revised by D-60 and design-78.

## Context

The template manages requirements and agents, but nothing learns: lessons reach the role lines only when
a person notices a failure and writes it up, as in the D-50 to D-56 round, and nothing is ever pruned.
The owner asked for a template whose agents watch the work and change their own prompts, roles,
workflow and structure, the owner gating, with no new tools; and for checks too strict to be relaxed.

## Decision

The formats below are the contracts' ([repo formats](../../../tools/repo/docs/contracts/repo/README.md)); this ADR names
them and does not repeat their fields.

1. **Checks name what they protect.** Hard invariants fail; the rest warn or go, as listed in
   [checks](../../design/adaptive/checks.md); the diff-size warning goes.
2. **Roles and task kinds are one file each**, `docs/roles/<name>.md` ([role](../../../tools/repo/docs/contracts/repo/role.md))
   and `docs/workflow/kinds/<name>.md` ([kind](../../../tools/repo/docs/contracts/repo/kind.md)), their folders `places`
   settings; the tools read them, not constants ([registries](../../design/adaptive/registries.md)). A
   kind's name is its tasks' ID word ([IDs](../../../tools/repo/docs/contracts/repo/ids.md), tadr-15). A kind has no paths:
   a check profile by path is a settings line, `checkProfiles` ([settings](../../../tools/repo/docs/contracts/repo/settings/planned.md)).
3. **A retro**, a task of the `retro` kind, runs when a goal ends (its last child lands; goals replaced
   milestone groups, feat-67), when one theme repeats in `adapt.themeRepeat` review notes whose verdict is
   `changes` (default 2), and at points the coordinator plans by the lands' size,
   never a fixed count (the owner, 2026-12-18 interview). It reads hard signals only: review verdict
   lines ([verdict](../../../tools/repo/docs/contracts/repo/verdict.md)) and land lines ([land](../../../tools/repo/docs/contracts/repo/land.md)).
   A theme needs two distinct tasks ([loop](../../design/adaptive/loop.md)). A lesson is a brief line in
   a role or kind file ending in its tag ([lesson](../../../tools/repo/docs/contracts/repo/lesson.md)): written by the builder of the retro's proposal, never the
   retro; its land carries `Lesson:`, `Evidence:` and `Retro:` lines; the lessons list counts it
   (`recurred`, `cited`); at `look again` it is kept, or removed if never cited and never recurred. A
   lesson that recurs becomes a check.
4. **Three tiers** ([self-change](../../design/adaptive/self-change.md)): soft context, by deltas of at most
   three items, lands after a review by an agent that did not write it, or by
   [tadr-14](tadr-14-a-small-docs-fix-may-be-made-on-main-by-the-coordinator-and.md)'s quick path within
   its limits (the owner, msg-20261219-4), and shows in `status.md`; structure (a kind or its steps, a settings line, an area, the review,
   coordinator and retro roles, a model downgrade, any line added to an `AGENTS.md`) waits on the owner;
   invariants never change by an agent. Owner-gated paths and fields, the gate's own enforcers among
   them, are the `ownerGated` setting; a commit touching one needs an `Owner-Approved: msg-YYYYMMDD-n`
   line naming a message the hook recorded ([request](../../../tools/repo/docs/contracts/repo/request.md)).
5. **Contracts first** ([contracts](../../design/adaptive/contracts.md)): every new format is a `0.x` contract
   before tool code; they are in [tools/repo/docs/contracts/repo/](../../../tools/repo/docs/contracts/repo/README.md).

## Consequences

- A specialised agent or a new kind of task is a reviewed file, not a Rust edit.
- Small changes to existing commands: `just land` writes `Check-Warnings:` ([land](../../../tools/repo/docs/contracts/repo/land.md)),
  `just review` writes a structured verdict line and the index reads it, literals become settings
  (`adapt`, `models`, `ownerGated`, `context`). No new command; the lessons list is generated by `just lists`.
- Review rounds per task are a flow profile's limit (tadr-14, [flow profiles](../../workflow/flow-profiles.md)),
  which the retro reads.
- The loop can be wrong; each change is one squash commit, undone by a revert, and looked at again.
