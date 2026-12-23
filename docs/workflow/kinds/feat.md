---
name: feat
description: "Builds product code or docs on the standard track: build, review, land."
branchType: feature
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# feat

Today's path. The builder builds in its worktree until `just check` passes; a reviewer that did not
build gives its verdict; the coordinator lands it.
