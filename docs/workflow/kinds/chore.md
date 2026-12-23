---
name: chore
description: "Upkeep that is neither product code nor a doc: dependencies, tooling, cleanup."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# chore

Upkeep; nothing a user sees changes.
The steps are feat's: build until `just check` passes, a review, a land.
