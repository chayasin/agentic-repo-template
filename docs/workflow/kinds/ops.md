---
name: ops
description: "Changes how the product is run or deployed, on the standard track."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# ops

Running and deploying; the environments are in the settings.
The steps are feat's: build until `just check` passes, a review, a land.
