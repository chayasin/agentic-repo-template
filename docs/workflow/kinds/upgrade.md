---
name: upgrade
description: "Applies one template version to this project: its migration steps, a commit each, reviewed, landed."
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# upgrade

One template version at a time ([long-running §6](../../design/adaptive/long-running.md#6-upgrades)).
The builder follows `docs/migrations/<version>.md`, a commit per migration, until `just check`
passes; a reviewer that did not build gives its verdict; the coordinator lands it. Records are never
rewritten.
