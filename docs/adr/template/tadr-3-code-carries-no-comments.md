---
id: "tadr-3"
status: "accepted"
date: "2026-11-30"
topic: "code-tools"
summary: "No comments in code; meaning lives in names, tests, contracts and ADRs"
status_note: "carried from the template"
amends: []
---
# tadr-3 — Code carries no comments

- **Status:** accepted · **Date:** 2026-11-30, carried from the template

## Decision

No comments in code, in any language: no line or block comments, no doc comments, no commented-out
code, no `TODO`, and no comments that switch a check off (`// @ts-expect-error`, `// oxlint-disable`).
Meaning lives elsewhere:

| What a comment would have said | Where it goes instead |
|---|---|
| What the code does | The names of the function, its arguments and its types |
| Why it behaves this way | The test that pins the behaviour, named as a sentence |
| Why it was designed this way | The ADR or the design doc |
| What a public interface promises | The contract in `docs/contracts/` |
| Work still to do | A task in `records/tasks/` |
| A check that must not apply | A change to the lint config, with its reason in the pull request |

## Consequences

- `just check` fails on any comment in source code ([tools/repo](../../../tools/repo/README.md)).
- Generated files are marked by living in a `generated/` folder, not by a header comment.
- Files that are not code (Markdown, JSON Schema `description` fields, YAML with a `description` key in
  place of a comment) are not affected.
