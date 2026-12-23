---
name: test
description: "Adds or fixes tests without changing product code, on the standard track."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# test

Tests only; a defect found is a fix task.
The steps are feat's: build until `just check` passes, a review, a land.
