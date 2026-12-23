# Task kinds

*Status: accepted, 2026-12-19, design-80: one file per task kind, its steps (a role and a gate each),
branch type and required sections ([kind contract](../../../tools/repo/docs/contracts/repo/kind.md),
[registries](../../design/adaptive/registries.md)). Written by hand until B2 generates this map. A kind
file's body is its purpose and steps only, so this folder is in `statusExempt.noStatus`
([settings](../../conventions/settings.yaml)).*

A kind's name is its tasks' ID word, `feat-71` ([IDs](../../../tools/repo/docs/contracts/repo/ids.md)). While this folder
holds a kind file, the tools take the kinds from the file names here, not from the settings' `kinds`
list. A new kind, or a change to a kind's steps, is Tier 1: the owner first
([self-change](../../design/adaptive/self-change.md)).

| File | Track | Steps |
|---|---|---|
| [feat.md](feat.md) | Standard build | builder, reviewer, coordinator |
| [fix.md](fix.md) | Standard build | builder, reviewer, coordinator |
| [docs.md](docs.md) | Standard build | docs, reviewer, coordinator |
| [design.md](design.md) | Standard build | builder, reviewer, coordinator |
| [refactor.md](refactor.md) | Standard build | builder, reviewer, coordinator |
| [perf.md](perf.md) | Standard build | builder, reviewer, coordinator |
| [test.md](test.md) | Standard build | builder, reviewer, coordinator |
| [chore.md](chore.md) | Standard build | builder, reviewer, coordinator |
| [ci.md](ci.md) | Standard build | builder, reviewer, coordinator |
| [ops.md](ops.md) | Standard build | builder, reviewer, coordinator |
| [upgrade.md](upgrade.md) | Standard build | builder, reviewer, coordinator ([long-running §6](../../design/adaptive/long-running.md#6-upgrades)) |
| [research.md](research.md) | Research | researcher, reviewer, coordinator ([tracks](../../design/adaptive/tracks.md)) |
| [poc.md](poc.md) | Research | researcher, builder, judge, coordinator ([§12](../poc.md)) |
| [retro.md](retro.md) | The loop | retro ([§13](../retro.md)) |
| [goal.md](goal.md) | Grouping | coordinator, when the last child lands |

Read by the tools since feat-110: `just start` takes the branch type, `just next` names the first
step's role and gate, `just task` writes the sections into a new task, and the structure check (S-5)
refuses a name that is not the file's, a role with no role file, a gate that is no justfile recipe.
