---
name: design
description: "Writes a design, plan or contract doc and the records it needs: build, review, land."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
---
# design

A design, a plan, a contract or an ADR, proposed. The builder writes it until `just check` passes; a
reviewer that did not write it gives its verdict; the coordinator lands it.
