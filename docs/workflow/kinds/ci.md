---
name: ci
description: "Changes the build pipeline, .github/workflows/, on the standard track."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# ci

The pipeline: read-only, no secrets, actions pinned by commit.
The steps are feat's: build until `just check` passes, a review, a land.
