# Checks diet: each check names what it protects

*Part of [Phase 2](README.md), piece 1. The checks: [structure check](../structure-check/README.md).*

## The short answer

Two kinds of check, told apart by what they protect:

- **Hard invariants** guard what an agent must never decide alone: the owner's words and folder,
  records that never change, the review apart from the build. They fail a commit and change only by an
  accepted ADR, as Rust's `forbid` lint level cannot be lowered.
- **Soft advice** covers shape, size, names and style. It warns, and is relaxed on evidence, as
  Kubernetes admission runs `warn` and `audit` before `enforce`.

A check with no rule behind it is clutter, as a rule with no check is a gap ([principles](../../principles.md)).
So the [structure check](../structure-check/README.md) says what each check **Protects**, and a check that protects nothing goes.

## The list

Evidence: this repo's history and the projects' reports.
How often each check fired is not recorded yet; the loop records it from now on ([loop.md](loop.md)).
2026-12-19, design-83: S-3, S-4, S-5, S-7, S-9, S-14 and S-15 built as below; 2026-12-19, feat-108: S-8 built; 2026-12-19, feat-109: S-17 built; S-1's deeper
warning wait ([structure check](../structure-check/README.md), the Planned line in its file).
2026-12-22, feat-120: S-4's row changed, the owner's answer to question-6 (msg-20261222-2).

| Check | Verdict | Change | Why |
|---|---|---|---|
| S-10 owner's folder | **Keep** | Done by D-55: judges only the paths a commit takes | Hard invariant |
| S-9 records immutable | **Keep, split** | Request words and no record deleted stay hard; "a numbered heading keeps its number" may break with a `Renumber:` commit line, as `Tree-Move:` | The numbering clause stops docs being reshaped |
| S-6 links resolve | **Keep** | | Objective breakage, cheap |
| S-5 headers | **Keep for records, warn for docs** | Record headers fail; a doc's status line warns | The index reads record headers |
| S-3 names | **Keep IDs, warn the rest** | Record names fail; kebab-case elsewhere warns | IDs are keys |
| S-8 maps and lists | **Keep fresh lists** | A stale generated list is fixed by `just lists` in `just commit`, not failed; a hand map warns. Built 2026-12-19, feat-108: a list stale where nothing regenerates it (`just check`, the hook, CI) still fails | Generated state must be right; hand maps are advice |
| S-14 branches | **Keep "no records on a work branch"** | The name pattern warns | The first guards the records lock |
| S-15 requirements | **Keep the history** | Append-only and "cites a real message" stay; the task-coupling rules warn | The ledger is optional; its coupling was heavy |
| S-12 imports | **Keep, per project** | Off while `imports.allowed` is empty, as now | Useful, product-specific |
| S-11, S-13 | **Keep as warnings** | | Already warnings |
| S-1 folders in the map | **Relax** | Fails at the top level, warns deeper | A new folder for a new kind is the growth path |
| S-4 doc length | **Relax** | Over the limit fails everywhere; over the aim warns for always-loaded files only (AGENTS.md, CLAUDE.md, the role files, status.md) | Bloat control matters where every agent pays |
| S-7 `§N` links | **Warn** | Pairs with S-9's numbering clause | Without the freeze, a fail is too strict |
| S-16 200 entries | **Keep** | | Folders people browse; no harm seen |
| S-17 file length | **Relax** | Fails only on files the change touches and grows; warns on the rest. Built 2026-12-19, feat-109 | It forced splits of files nobody was changing |
| `maxDiffLines` warning | **Remove** | Done 2026-12-19, feat-104: the warning is gone; the setting is deprecated, removed by a later task; 2026-12-19, feat-105: the setting removed | Fires on 28–53% of lands in three repos; no review note names size as a cause ([POC](research/retro-poc.md)) |
| S-2 empty folders | **Keep (was Remove)** | 2026-12-19, design-81: the owner keeps S-2 (question-4, msg-20261218-55); the diet drops only the diff-size warning | Tidiness only; blocks scaffolding a new kind |
| No code comments | **Owner's call** | Agents may propose, never change | An owner's style rule ([tadr-3](../../adr/template/tadr-3-code-carries-no-comments.md)) |

## Relaxing a check later

The same path for any check, with what exists:

1. **Evidence**: the retro counts how often it fired, what it blocked, what it caught ([loop.md](loop.md)).
2. **Proposal**: a proposed ADR saying what the check protects and what is lost.
3. **The owner accepts**; the settings line is owner-gated ([self-change.md](self-change.md)).
4. **Demote**: one line in `warnOnly`, or a dated row in `exceptions`.
5. **Look again**: after the date, no harm seen, remove it; harm seen, promote it back.

Never in the task the check blocked: a check is relaxed in its own task, so no agent loosens the rule
that stands in its way. 2026-12-19, design-86: enforced; `warnOnly` and `exceptions` judge a branch as
both it and `main` hold them, so a relaxation counts only once it lands (S-26).

## Cost

Mostly settings lines and a column in one doc. Rust: split S-9's clause, scope S-17 to the diff, the
fail/warn split by path for S-1, S-3, S-4, S-5, and delete S-2 and the diff warning (2026-12-19, design-81: S-2 stays, the owner's answer to question-4; only the diff warning goes). Each change
keeps its failing and passing tree.
