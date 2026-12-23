---
name: docs
description: "Writes or changes a doc, not code, on the standard track: write, review, land."
steps:
  - { role: docs, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# docs

A doc is the result. The docs agent writes it until `just check` passes; a reviewer that did not
write it gives its verdict; the coordinator lands it.
