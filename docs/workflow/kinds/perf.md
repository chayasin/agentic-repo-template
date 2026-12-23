---
name: perf
description: "Makes code faster or smaller, measured before and after, on the standard track."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# perf

The numbers before and after are in the task's result.
The steps are feat's: build until `just check` passes, a review, a land.
