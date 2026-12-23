---
name: fix
description: "Fixes a defect in landed code or docs on the standard track: build, review, land."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# fix

A defect in what landed. The builder fixes it, with a test where code changed, until `just check`
passes; a reviewer that did not build gives its verdict; the coordinator lands it.
