# Contract: an owner's message, recorded by hook or by hand

*Status: draft, version 0.1, 2026-12-18, task design-69 (`D-69`). Contract 14 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); its use: the gate,
[self-change](../../../../../docs/design/adaptive/self-change.md). Shared rules: [README](README.md). Schema:
[repo-request.json](../../../contracts/repo-request.json).*
*2026-12-24, fix-136: an approval also needs owner words: none, or only editor blocks, an unclosed one included, is refused.*

A request file, `records/requests/YYYY/MM/<date>-<order>-<slug>.md`, holds the owner's messages, one
`## msg-…` section each. Its header (`date`, `order`, `messages`) does not change. This contract is one
section: its ID, its time, the owner's words, and, new, **how the words were recorded**, so that only a
message the hook captured can approve an owner-gated change (`Owner-Approved:`, build step B4).

| | |
|---|---|
| Written by | `repo` only: the inbox's flush, on `main` in the main checkout; never by hand |
| Read by | `just find`, `just related`, `just context` (a task's `from:`); requirements (S-15); S-9, which keeps every section byte for byte; the gate (B4) |
| Place | the `requests` place in the settings; a folder a month, file per session ([folders](../../../../../docs/design/folders.md)) |

## How words arrive today, and what changes

Every path writes a line to the inbox, `.git/repo-inbox/`, and `repo request --flush` (the flush) files
them. Today the flush drops the line's `session_id`, so a section cannot tell how it came.

| Path | Who | Recorded |
|---|---|---|
| `UserPromptSubmit` hook, `record-request.sh`, `repo capture` | the owner types into Claude Code | `hook` |
| `PostToolUse` on `AskUserQuestion`, `record-answers.sh`, `repo capture-answers` | the owner picks an answer | `hook` |
| The fallback file, `repo-inbox.fallback.jsonl`: a hook's raw payload when `repo` was missing | either hook | `hook` |
| `just request`, words on stdin (inbox `session_id: "request"`) | an agent or a person, for words given elsewhere | `hand` |

No path files a prompt that opens with a known harness form, attributes or not: `<agent-message>`,
`<cross-session-message>`, `<teammate-message>`, `<task-notification>` and the others listed in
`src/record/inbox.rs`, a loop's tick, a `[… NOT USER INPUT]` line. After a leading
`<system-reminder>`, the text inside it and after every closing tag is judged the same way, so a tag quoted
in an agent's message hides nothing; a reminder with nothing after it is skipped. A form not listed is still filed
(2026-12-22, fix-122: a subagent's report was filed as msg-20261222-3, `hook`).

What changes, built in B4:

1. The inbox line gains `"by": "hook"` or `"by": "hand"`, set by the writer above; a line with none is
   filed `hand`. The fallback's raw payloads are the hooks' and are filed `hook`.
2. The flush writes it as the heading's third part: `## msg-20261218-30 · 04:10 · hook`.
3. The ID is a word (owner, R-20261218-35 to -38):
   `msg-YYYYMMDD-n`. The old `R-YYYYMMDD-n` is read as its alias; renaming is design-70 (`D-70`).
4. A section written before has two parts and reads as `hand`; S-9 keeps it as it is. An old message
   cannot approve a gated change: the owner sends a new one.

## The section

What the schema judges is the section read as a JSON object:

| Field | Type | Required | Meaning |
|---|---|---|---|
| `id` | `msg-YYYYMMDD-n`, or the alias `R-YYYYMMDD-n` | yes | The UTC day and that day's counter, from 1, across the day's files |
| `time` | `HH:MM`, UTC | yes | When the inbox took the words |
| `recorded` | `hook` or `hand` | no; absent = `hand` | How the words came; written for every new section |
| `words` | text, not blank | yes | The owner's words byte for byte, in a fence of backticks longer than any run in them |

The heading is `## <id> · <time> · <recorded>`, with ` · ` (space, U+00B7, space) between parts; a
blank line, the fence, the words, the fence. Nothing else: no session ID, no author, no summary.

## Invalid

The schema refuses (a case each in [repo-request.cases.tsv](../../../contracts/repo-request.cases.tsv)):

| Case | Example |
|---|---|
| `unknown-recorded` | `recorded: agent` |
| `id-bad-form`, `id-zero` | `msg-2026-12-18-11`; `msg-20261218-0` |
| `time-with-seconds`, `time-out-of-range` | `02:46:10`; `24:05` |
| `missing-words`, `blank-words` | no words; spaces and a tab only |
| `session-field` | `session: 4f1c2a`: the hook's session ID is not kept |

The check refuses: an ID whose day is not its file's day, or used twice; counters of a day out of order
or with a gap; a heading or words changed after the commit that added them (S-9, so `hand` never becomes
`hook`). B4 refuses an `Owner-Approved:` line that names a message not on `main`, one recorded `hand`,
or one later than the commit, or one whose words are not the owner's (below); S-10's line for
`human_review/` is judged the same way.

**Words that cannot approve** (2026-12-24, fix-133). A message filed `hook` may still hold an agent's
or system text, so the gate reads the words in the fence too. Characters that do not show are dropped
and any line break counts, then it refuses:

| Where | Refused |
|---|---|
| The whole | A section with no fence, or words that are empty |
| Opening, after blank space, backslashes and closed `<ide_…>` blocks | Nothing left (only editor blocks), `<` (an unclosed `<ide_…` too, whatever follows it), `[`, or a harness opening of `src/record/inbox.rs` |
| Any line, after blank space | `<` or `</` and `agent-message`, `cross-session-message`, `teammate-message`, `task-notification`, `system-reminder` or `system-note`, any case, backslashes or not |

Words after closed editor blocks pass. A tag named inside a line, or after `` ` ``, `>` or `-`, passes: the owner may write about agents. The
owner sends a refused approval again as a plain message; filing and records do not change.

**What `hook` proves.** The path, not the person: an agent with a shell can write the inbox itself.
`hook` stops the honest slip, an agent's own `just request` counted as approval; it is not a signature.

## Example

Its section is the example [repo-request.example.json](../../../contracts/repo-request.example.json);
an old one, the case `before` in [repo-request.cases.tsv](../../../contracts/repo-request.cases.tsv).

````markdown
## msg-20261218-11 · 02:46 · hook

```
we design the contract first tho, the document and spec (of the repo) build later, forcus on the research.
```
````

## The view

Read from the index's `sections` (heading, line), as it stands today; a file's first, headerless section
repeats the title's heading, so the last line of a heading is the one kept.

```sql
CREATE VIEW requests AS
WITH h AS (
  SELECT s.path AS path, MAX(s.line) AS line,
    substr(s.heading, 1, instr(s.heading, '-') - 1) AS form,
    substr(s.heading, instr(s.heading, '-') + 1) AS rest
  FROM files f JOIN sections s ON s.path = f.path
  WHERE f.kind = 'request'
    AND (s.heading GLOB 'msg-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[1-9]*'
      OR s.heading GLOB 'R-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[1-9]*')
  GROUP BY s.path, s.heading
), c AS (SELECT h.*, instr(rest, ' · ') AS cut FROM h)
SELECT CAST('msg-' || substr(rest, 1, cut - 1) AS TEXT) AS id,
  CAST(CASE form WHEN 'R' THEN 'R-' || substr(rest, 1, cut - 1) END AS TEXT) AS alias,
  CAST(substr(rest, 1, 4) || '-' || substr(rest, 5, 2) || '-' || substr(rest, 7, 2) AS TEXT) AS day,
  CAST(substr(rest, 10, cut - 10) AS INTEGER) AS n,
  CAST(substr(rest, cut + 3, 5) AS TEXT) AS time,
  CAST(CASE substr(rest, cut + 8) WHEN ' · hook' THEN 'hook' ELSE 'hand' END AS TEXT) AS recorded,
  CAST(path AS TEXT) AS path, CAST(line AS INTEGER) AS line
FROM c WHERE cut > 0;
```

`id` is always the word form; `alias` is the `R-…` form when the heading still has it. B4's question
is one row: `SELECT recorded, day, time FROM requests WHERE id = ?1 OR alias = ?1`. Tried on this
repo's index: 109 sections, 109 IDs, every one `hand` until B4 lands.

## Changes

- 0.1, 2026-12-18, design-69: first draft; IDs in the word form `msg-…`, `R-…` an alias.
- 2026-12-19, design-86: built; the inbox line's `by`, the heading's third part, and the gate (S-26).
- 2026-12-24, fix-133: the gate refuses an approval whose words are an agent's or system text.
- 2026-12-24, fix-136: and one with no owner words: empty, no fence, editor blocks only or unclosed.
