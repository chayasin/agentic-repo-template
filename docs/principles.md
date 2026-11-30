# Principles — the rules that cannot bend

*Status: draft, 2026-11-30, from the template: to be written from the owner's scope note
([human_review/initialise_scope.md](../human_review/initialise_scope.md)) in task D-1, then accepted by
the owner. A change to an accepted principle needs an ADR the owner accepts
([AGENTS.md rule 1](../AGENTS.md)).*

## The hard rules

Each rule says what must always hold, why, and the check that holds it. A rule with no check is a gap,
named until a check exists.

| # | Rule | Why | Check |
|---|---|---|---|
| 1 | {{e.g. "User data never leaves the device unencrypted"}} | {{the reason, in the owner's words where they exist}} | {{a lint rule, a test, an end-to-end run}} |
| 2 | {{…}} | | |

## How we decide

1. **The user first.** {{Who the user is; what they must always be able to do.}}
2. **Simple over clever**, in the product as in the code ([conventions §9](conventions/simple-code.md)).
3. **Measured over claimed.** A decision that rests on a number measures it first and keeps the
   measurement in `reference/`.
