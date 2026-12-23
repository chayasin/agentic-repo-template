# What the tools print to agents: JSON lines, TOON, TSV, a markdown table (the POC)

*Part of [Phase 2 research](README.md). Task D-62, asked by the owner in R-20261218-17 and -18;
corrected by D-64 after R-20261218-22 to -24, 2026-12-18. Code and outputs in the session's scratchpad,
not the repo, until POCs have a home (R-20261218-11).*

## The question and the verdict

Would agents get the same answers for fewer tokens if the tools printed
[TOON](https://github.com/toon-format/spec) (Token-Oriented Object Notation), TSV or a markdown table
instead of what they print today? Every count here is **tokens**. The answer depends on one thing: **do the
rows share their keys?**

- **Flat rows with the same keys**: a header line with tab-separated rows (TSV) is smallest; TOON is next.
- **Objects whose entries share keys**: TOON's keyed tables edge out compact JSON (about −1.5%), and keep
  nesting TSV cannot.
- **Irregular nested data**: compact JSON wins or ties (TOON +6.7% on mixed key sets, −0.3% on `context`).
- **Against pretty-printed JSON**, the baseline of TOON's own benchmarks, TOON is always smaller.

Markdown tables are for people (they render in VS Code and GitHub), not agents: the owner (R-20261218-20)
and the numbers agree. Accuracy did not differ between formats.

## Where JSON is used today

| Place | Today | Read by |
|---|---|---|
| `just sql` output | **JSON lines**: one compact JSON object per row | agents; scripts through `jq` |
| `just find`, `related`, `context` output | plain compact text | agents |
| Headers of records and docs | YAML at the top of each file | people, agents, the index |
| `contracts/` schemas and fixtures | JSON Schema, **planned** (C1 adds the first) | the Rust check |
| Claude Code settings, hook payloads, the request inbox | JSON (`.claude/settings.json`; hook input; inbox files, with a `.jsonl` fallback) | Claude Code and the hooks, not agents |

So the only JSON an agent reads is `just sql`'s. For the other three tools the POC built JSON from their
text to compare formats on the same data; that JSON exists nowhere else.

## Method

Five real outputs, read-only: `just sql` over `fields` (200 rows) and tasks (60), `just find "review"`,
`just related` on the plan's README, `just context D-61`; plus `fields` regrouped as one object per file.
Formats: as printed, JSON lines, compact JSON, pretty JSON (2-space indent), TOON by an encoder written to
spec v4.4 (working draft, 2026-10-08; 23 test cases, most from its Appendix A), TSV with a header line, a
markdown table, YAML. Tokens: `o200k_base` (tiktoken), a proxy for Claude's tokenizer. Accuracy: 10
questions a sample, one haiku agent per format (as printed, JSON lines, TOON, markdown), reading only.

## Results, in tokens

| Sample | Pretty JSON | Compact JSON | TOON | TSV | As printed |
|---|---:|---:|---:|---:|---:|
| `fields`, 200 flat rows | 14,456 | 11,501 | 9,775 | **9,597** | 11,698 (JSON lines) |
| tasks, 60 flat rows | 2,939 | 1,981 | 1,483 | **1,311** | 2,038 (JSON lines) |
| `related`, 55 rows | 1,754 | 1,039 | 763 | **703** | 706 (text) |
| `find`, 10 hits | 850 | 692 | 626 | **599** | 612 (text) |
| `context`, nested | 465 | 363 | 362 | — | **332** (text) |
| By file, 26 entries, **8 different key sets** | 5,428 | **4,709** | 5,024 | — | — |
| The same, split into groups that share keys | — | 4,709 | **4,647** | — | — |

Accuracy, of 50: as printed 50, JSON lines 50, TOON 49 (a count), markdown 49 (an ID; its `context` read
as printed). TSV was measured for tokens only. Markdown tables cost 6 to 12 points more than TSV.

## What it shows

1. **TOON saves where keys repeat**: −10% to −27% against compact JSON on flat rows, −26% to −57% against
   pretty JSON. TSV saves a little more there, with no new format.
2. **The +6.7% was not "TOON is bad for objects".** The by-file sample mixed ADRs, tasks and sessions with
   eight different sets of fields, so the spec (§9.5) required TOON's indented form, which costs about what
   JSON's braces do. Grouped by shared fields, TOON's keyed tables are −1.3% against compact JSON counted the same way
   (both unescaped): a small edge, not a large one.
3. **On irregular nested data compact JSON wins or ties**: TOON is −0.3% on `context` and +6.7% on the
   mixed by-file sample; today's text is smaller still.
4. **Shape beats notation**: one row per record, not per field, cut `fields` 60% in plain JSON.

## What it suggests

- **`just sql`**: print rows as TSV with a header line by default; JSON lines behind a flag for scripts
  (proposed for B6; decided with the contracts).
- **`find`, `related`, `context`**: keep their compact text.
- **TOON**: none needed today. It becomes a candidate when a tool prints a collection of objects that share
  keys and need nesting; the edge over compact JSON is small, so measure first.
- **Shape first**: the contracts' typed views return one row per record, so their rows share keys.
- **People**: markdown tables stay in docs. Whether always-loaded docs (AGENTS.md, role files, `status.md`)
  should change their tables is a question for the byte budget ([long-running §7](../long-running.md#7-the-budget)).

## Limits

A proxy tokenizer; one trial per format; haiku only; lookup and count questions; TSV and the grouped TOON
measured for tokens only. The encoder has no decoder, so no round-trip proof.
