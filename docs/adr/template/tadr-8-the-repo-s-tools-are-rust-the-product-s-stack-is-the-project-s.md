---
id: "tadr-8"
status: "accepted"
date: "2026-11-30"
topic: "code-tools"
summary: "The repo's own tools are one Rust binary, built for speed by doing only the changed work; a project's product stack is its own, chosen fastest first"
status_note: "asked for and approved by the owner in R-20261130-9"
amends: ["tadr-5"]
---
# tadr-8 — The repo's tools are Rust; the product's stack is the project's

- **Status:** accepted · **Date:** 2026-11-30, approved by the owner in
  R-20261130-9
- **Source:** the owner's messages R-20261130-5,
  R-20261130-7,
  R-20261130-6; the design and its
  measurements, [the tools in Rust](../../design/tools-in-rust.md)

## Context

The TypeScript tools took 0.8 s, 4.4 s and 5.0 s for three checks at a year of records, mostly from
work that grew with the whole archive. The owner will not accept that, chose Rust, and asked for the
fastest design, not a plain port. The owner also separated two things: the template's internal work
must be solid and fixed; the stack of the product built from it may vary.

## Decision

1. **The repo's own tools are one Rust binary**, `tools/repo`, pinned by `rust-toolchain.toml`, held
   to the simple-code limits by clippy, tested by unit and end-to-end tests. `just` calls it. It
   replaces `tools/index` and `tools/code-check` step by step (task D-8); then Bun leaves the template.
2. **Speed by design:** each command reads only the files whose time or size changed; checks are
   queries over the index with hash sets, never a scan per file; folders and lists stay small
   ([folders](../../design/folders.md)). The budgets in the design are held by design and measured by hand (status 2026-11-30: there is no `just bench`; a bench is future).
3. **SQLite with FTS5 stays the index** (tadr-5), now bundled in the binary.
4. **The product's stack is the project's choice**, made once in D-2 by
   [choosing the stack](../../design/choosing-the-stack.md): the fastest choice first (Rust, then Go,
   then Bun; SolidJS; uv for Python), a slower one only for a named reason.

## Consequences

- At a year of records: links and maps checked in 90 ms, `find` in 49 ms, a refresh in 31 ms.
- A project needs the Rust toolchain to work on the repo, whatever its product is written in;
  `just setup` builds the binary.
- Until D-8 ends, two tool languages live side by side; each command moves with its tests, in one
  change, so none runs twice.
