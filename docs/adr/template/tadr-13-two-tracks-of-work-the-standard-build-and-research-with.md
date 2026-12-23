---
id: "tadr-13"
status: "accepted"
date: "2026-12-18"
topic: "how-it-works"
summary: "Two tracks of work: the standard build, and research with proofs of concept"
status_note: "taken by the owner in msg-20261219-4"
amends: []
---
# tadr-13 — Two tracks of work: the standard build, and research with proofs of concept

- **Status:** accepted · **Date:** 2026-12-18; 2026-12-19, design-78: revised to the contracts
  ([POC card](../../../tools/repo/docs/contracts/repo/poc.md), [kind](../../../tools/repo/docs/contracts/repo/kind.md)); the standard kind is
  `feat`, not `feature` ([tadr-15](tadr-15-records-are-filed-by-the-day-they-opened-ids-are-kind-words.md)); the fence's check profile is a settings line, not the kind's; no
  decision overturned; 2026-12-19, docs-106: accepted by the owner in msg-20261219-4, who named the
  research kind `research`
- **Source:** the owner, R-20261218-10 and R-20261218-12; tasks D-58, D-60, design-78; design [tracks](../../design/adaptive/tracks.md); research [poc-track](../../design/adaptive/research/poc-track.md)

## Context

A project's work is normally two parts (the owner, R-20261218-10): the standard build, and research,
whose most important output is the POC of a solution. Today research writes docs only; POC code has no
home, so D-59's lived outside the repo. Practice (spikes, Shape Up, Rust experiments, LLVM, Kubernetes)
agrees: question and measure first, a time-box, fenced from the product, a kept verdict, a rewrite on
adoption. The common failure is the prototype that becomes the product, likelier with agents.

## Decision

1. **Two tracks**: the standard build (kinds `feat`, `fix`, `docs`), unchanged; and research
   (`research`, `poc`) ([tracks](../../design/adaptive/tracks.md)). A kind's name is its tasks' ID word
   ([kind](../../../tools/repo/docs/contracts/repo/kind.md), tadr-15). The research kind is `research`, the owner's choice
   (msg-20261219-4, 2026-12-19); today's `spike` (`kinds` in [settings.yaml](../../conventions/settings.yaml))
   is renamed to it by design-80.
2. **A POC is a card plus throwaway code**, in its own folder under `poc/` on `main`: time-boxed by an
   appetite, its measure decided before the first attempt, closed by a verdict, and promoted only by the
   path in point 5. Its code is removed at the verdict; the card keeps the commit. The card's folder,
   fields and sections are the contract's ([POC card](../../../tools/repo/docs/contracts/repo/poc.md)).
3. **A judge that built nothing** reruns it against its measure, which froze at the first attempt; a
   later change is a dated line in the card the judge reads.
4. **The fence**: nothing outside `poc/` imports it; hard rules hold; code-shape checks and tests are off
   there by a path profile in the settings, `checkProfiles`, never by the kind (a check judges files,
   not tasks; [kind](../../../tools/repo/docs/contracts/repo/kind.md)); no code comments, as everywhere.
5. **Promotion is a rewrite**: adopted POCs become `feat` tasks under every check, listed in the
   card's `promotes`, the link's one home; tracer mode when the question is behaviour inside the real
   system.

## Consequences

- A POC is fast to make and safe to leave; a dropped one stays findable and is not tried again blind.
- To build: the card's check, the expiry warning, and `checkProfiles` (named apart from tadr-14's
  `flow.profiles`, [settings](../../../tools/repo/docs/contracts/repo/settings/planned.md)); tadr-11's registries carry the
  `poc` kind.
