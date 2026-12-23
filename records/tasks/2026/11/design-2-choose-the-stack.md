---
id: "design-2"
alias: "D-2"
milestone: "M1"
state: "open"
title: "Choose the stack"
result: "an ADR"
from: []
blocked_by: []
next: 2
opened: "2026-11-30"
kind: "design"
---
# design-2 — Choose the stack

The language, the framework, the build tool, the test runner, chosen from the scope by
[choosing the stack](../../../../docs/design/choosing-the-stack.md): the fastest first, a slower one only
for a named reason; measured where a number decides it (`docs/reference/`). Ends in an ADR, proposed. The
language's own rules go in `docs/conventions/`, its checks are added to the
`justfile`'s `check` recipe and `docs/workflow/checks-and-done.md`.
