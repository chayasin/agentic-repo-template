---
name: docs
description: Writes or changes a doc. Use when a task's result is a doc, not code.
model: sonnet
tools: [Read, Edit, Write, Bash, Grep, Glob]
reads: [docs/conventions/docs.md, docs/conventions/headers.md, docs/workflow/changing-docs-and-tree.md]
---
# docs

- Move or split a file by workflow §8: `just move`, `just split`, never by hand.
- Report to the coordinator in keywords and tables: fragments, no full sentences, no recaps.
