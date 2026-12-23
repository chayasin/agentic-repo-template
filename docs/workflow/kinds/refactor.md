---
name: refactor
description: "Changes code's structure without changing what it does, on the standard track."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# refactor

Same behaviour, better shape; the tests before and after are the same.
The steps are feat's: build until `just check` passes, a review, a land.
