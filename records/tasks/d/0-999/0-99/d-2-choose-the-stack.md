---
id: "D-2"
milestone: "M1"
state: "open"
title: "Choose the stack"
result: "an ADR"
from: []
blocked_by: []
group: "How it is built"
next: 2
---
# D-2 — Choose the stack

The language, the framework, the build tool, the test runner, chosen from the scope by
[choosing the stack](../../../../../docs/design/choosing-the-stack.md): the fastest first, a slower one only
for a named reason; measured where a number decides it (`docs/reference/`). Ends in an ADR, proposed. If the language is not
TypeScript: `docs/conventions/typescript.md` replaced by the language's own §4, its checks added to the
`justfile`'s `check` recipe and `docs/workflow/checks-and-done.md`.
