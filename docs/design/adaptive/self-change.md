# Tiered self-change: what agents change alone, what waits on the owner

*Part of [Phase 2](README.md), piece 4. The proposals come from [the loop](loop.md).*

## The short answer

Three tiers, by what a mistake would cost. Claude Code's own docs draw the same line: memory and
CLAUDE.md are advice; enforcement is a hook. Advice may change freely and be reviewed; enforcement
changes only with the owner.

| Tier | What | Who adopts | The owner sees |
|---|---|---|---|
| **0 Soft context** | Brief lines, a role's reading list, its description; a new role for an existing kind; workflow prose; a doc split or renamed. **Deltas only**: at most three items in one file; at its length cap, net zero or less | A task, built, reviewed by an agent that did not write it, landed | `status.md`, "Adapted since": each Tier 0 land since the last session, one line each |
| **1 Structure** | A new kind or a kind's steps; a settings line; a check relaxed or removed; a new top-level folder; an area file, made or changed; an ADR; **the review, coordinator and retro roles** (the judge and the proposer); **a model downgrade**; **any line added to AGENTS.md or CLAUDE.md**; a Tier 0 change past its size | A proposed ADR or question; the owner accepts; then a task | Waits on the owner, as proposed ADRs do now |
| **2 Invariants** | The principles; `human_review/`; record immutability; review apart from build and land (tadr-10); this tier table | Never an agent | Only the owner changes these, by an accepted ADR |

2026-12-19, docs-106: a Tier 0 change within tadr-14's limits may also take its
[quick path](../../workflow/changing-docs-and-tree.md#the-quick-path), with no review (the owner,
msg-20261219-4; [tadr-11](../../adr/template/tadr-11-the-template-adapts-itself-a-retro-loop-and-tiered-self.md)).

## Enforced, not just written

Writing the tiers in a doc is advice; the check makes them hold.

- **Owner-gated paths**, a setting beside `ownerPaths`: `docs/principles.md`,
  `docs/conventions/settings.yaml`, this file, `docs/workflow/kinds/`, an ADR's `status: accepted`,
  and **what enforces the gate**: `tools/repo/src/check/`, `tools/repo/hooks/`, `.claude/settings.json`,
  `.github/workflows/`, `justfile`. A commit that changes one needs an `Owner-Approved: R-…` line, as
  S-10 already asks for `human_review/`. Without the enforcers on the list, a Tier 0 edit could remove
  the gate.
- **The line is verified, not trusted**: the check confirms the named `R-…` is a recorded message on
  `main` **captured by the hook** (a message recorded by hand with `just request` does not count), dated before the commit, its words not an
  agent's or system text ([request](../../../tools/repo/docs/contracts/repo/request.md#the-section), fix-133). Today
  ([owner.rs](../../../tools/repo/src/check/owner.rs)) only the line's presence is checked; this closes that.
- **The relaxing task is never the blocked task** ([checks.md](checks.md#relaxing-a-check-later)): a
  branch whose commits change a check's settings may not also change what that check judged.
- **The reviewer differs from the builder**, as now; for a change to a role file, the reviewer is not
  that role either.

2026-12-19, design-86: built as S-26 ([structure check](../structure-check/README.md)): the Tier 0 cap judges
role files (list items, and growth at the aim); "the reviewer is not that role" means the file of a role
that reviews (a `just review` step) needs `Owner-Approved:`, the owner standing in as its reviewer.

- **Evidence is quoted, never followed**: text from review notes or upstream reports never enters a
  role file as an instruction; the builder writes the line, the evidence is linked.
- **At most three Tier 0 lands a retro**, so the owner's view stays readable and each one's effect apart.

## Undo

Every change lands as one squash commit with `Lesson:`, `Evidence:` and `Retro:` lines ([contracts](contracts.md) 9), so a lesson that hurts is one
`git revert` and a task. The retro looks again at each adapted item at its date.

## Why Tier 0 needs no owner step

The owner asked for a template that adapts itself. If every brief line waited on the owner, the loop
would run at the owner's speed, which is the by-hand loop of today. Tier 0 changes are advice, reviewed,
visible, and undone in one commit. **The owner chose this** in the 2026-12-18 interview
([README](README.md#what-the-owner-decided), decision 7).
