---
id: "tadr-16"
status: "accepted"
date: "2026-12-22"
topic: "records"
summary: "The template's own ADRs are tadr-n, apart from a project's; the ADR index is by topic, in force only"
status_note: ""
amends: ["tadr-15"]
---
# tadr-16 — The template's own ADRs are tadr-n, apart from a project's; the ADR index is by topic, in force only

- **Status:** accepted · **Date:** 2026-12-22 (accepted by the owner in msg-20261222-23; the narrower scope, msg-20261222-25)
- **Source:** the owner, msg-20261222-23, msg-20261222-25; task design-127

## Decision

1. The template's own ADRs are `tadr-<n>`, flat in `docs/adr/template/`, counted apart from a project's.
2. A project's ADRs stay as tadr-15 files them: `docs/adr/YYYY/MM/adr-<n>-<slug>.md`, from 1.
3. `adr-11` or `ADR-0011` in an older record names `tadr-11` while no `adr-11` exists.
4. Every ADR names a `topic` from the settings; a project edits the list.
5. The index is generated: proposed first, then in force by topic, one line each, a page per topic when
   long; superseded and rejected on `past.md`. `just find` shows an ADR's status on its hits.
6. A new ADR writes the decision first, then why, then consequences.

The contract: [ADR](../../../tools/repo/docs/contracts/repo/adr.md).

## Why

The owner's aim: easy to use, few tokens, many ADRs, easy to search for people and agents.

- One count for both let a later template release take a number the project had used.
- One table of every ADR would pass the 150-line limit at about 140 ADRs.
- Flat folders for a project's ADRs were weighed and dropped: agents answered 10 of 10 on the date
  folders at 15 and at 150 ADRs, so the move was not proven to gain anything.

## Consequences

- The fifteen ADRs of the template became tadr-1 to tadr-15, words unchanged but for IDs and links.
- Records keep the old names; some of their links to the old paths stay until fixed on `main`.
- A project reads the template's ADRs and writes its own; upgrading an older project is not covered.
