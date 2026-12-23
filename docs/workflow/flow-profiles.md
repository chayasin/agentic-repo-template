# Flow profiles — how much checking a task gets

*Part of [Workflow — how work moves from an idea to `main`](README.md), §11. Status: accepted, 2026-12-18,
from [R-20261218-26](../../records/requests/README.md) and R-20261218-30; the owner chose the
trade-off to be one setting.*

## 11. One setting, three levels

Speed and accuracy trade against each other, so the template has one setting, `flow.profile` in
[settings.yaml](../conventions/settings.yaml), and three named levels. Each level is a row of knobs in
that file; this page says what a knob means, never what it is set to. `just flow` prints the active
row, `just flow <knob>` one value. `just check structure` fails (S-18) a missing `flow` or a `profile:` the table does not name. Change the level by editing `profile:`; change a level by editing
its row. Nothing else holds a copy. `just review` and `just land` read the profile from `main`'s settings; only when `main` has no `flow` yet (a repo adopting this) do they read the branch's, and a branch never overrides a `flow` that `main` has.

## First, what helps both

A profile only trades what is left after these, which make a task faster **and** more accurate:

1. **A machine checks it, not a reviewer.** Format, lint, tests, structure, contracts, no comments, file
   and doc length, links: `just check` ([§3](checks-and-done.md)). A reviewer never reads for what a
   check catches; a rule found by reading twice becomes a check.
2. **Acceptance lines in the task.** Under `## Acceptance`, each line a test, a command or a visible
   fact, so the builder ticks its own task before review ([§2](from-message-to-task.md)).
3. **The reviewer gets the diff, the acceptance lines and the kind's checklist**
   ([§9](code-review.md)), not the whole repo.
4. **Checks scoped to the change.** `just check changed <base>` runs the Rust checks only when the
   change touches `tools/`, `.cargo/`, `justfile`, `.github/` or `docs/conventions/settings.yaml`, which the
   Rust tests read (`repo tool-untouched`, one rule).
5. **One records commit a step** ([§2](from-message-to-task.md)).

## The knobs

| Knob | Meaning | Read by |
|---|---|---|
| `reviewHigh` | Model of the review for a high-risk change: code, contracts, principles, gates, hooks, owner-gated paths | the coordinator, when it starts a review ([§9](code-review.md)) |
| `reviewLow` | Model for a low-risk change: research, design, plan docs | the same |
| `reviewRounds` | Most reviews one task gets. A later round reads only what the round before asked; after the last, a must-fix still open goes to `just ask`, the rest is noted in the task | the reviewer, the coordinator |
| `secondReviewer` | A high-risk change gets a second review by another agent, who does not see the first one's notes; either `changes` stops the land | the coordinator |
| `rustAtLand` | `scoped`: `just land` runs the Rust checks only for a change touching the tool; `always`: every land | `just land` |
| `quickPath` | Whether the coordinator may make a small docs fix straight on `main` ([§7](changing-docs-and-tree.md)); on in `fast` and `balanced`, off in `careful` ([tadr-14](../adr/template/tadr-14-a-small-docs-fix-may-be-made-on-main-by-the-coordinator-and.md), accepted) | the coordinator |
| `quickPathMaxLines` | The most changed lines a quick-path fix may have | the coordinator |
| `fullCheckBeforeReview` | `just review <ID> approve` needs a green full `just check` on the branch; a `changes` verdict does not | `just review` |

A release always runs the full check, whatever the profile.

## The levels

| Level | For | In short |
|---|---|---|
| `fast` | a strong model, low-risk work, an owner in a hurry | One cheaper review, no second reviewer, the widest quick-path limit once it is allowed |
| `balanced` | the default | Opus for high-risk, sonnet for low; two rounds; scoped Rust checks; a small quick-path limit once it is allowed |
| `careful` | a small or local model that needs much checking | Opus for both, three rounds, a second reviewer on high-risk, Rust checks every land, a green full check before any approval, no quick path |

## Adding a knob or a level

A level is one more row under `flow.profiles`; a knob is a field of every row, read through
`Settings::active_profile` in `tools/repo/src/branch/flow.rs`. A knob a tool does not read is
documented here as read by an agent; it is never written into a doc as a number.
