# Conventions: docs

*Part of [Conventions](README.md), §8. How a doc changes is [workflow §7](../workflow/changing-docs-and-tree.md);
the values below live in [settings.yaml](settings.yaml). Built to last
([AGENTS.md rule 11](../../AGENTS.md)): what is fixed and what is a setting is the last section. 2026-12-19, design-83, the checks diet ([tadr-11](../adr/template/tadr-11-the-template-adapts-itself-a-retro-loop-and-tiered-self.md)): a kebab-case name, a doc's status line, a "§N" link and a long doc outside the always-loaded files warn; a renumbering says `Renumber:`.*
*2026-12-22, feat-120: a doc over the aim warns only if always loaded; over the limit every doc fails; the owner, msg-20261222-2.*
*2026-12-19, feat-113: an ADR is filed by its date as every record; the owner, msg-20261219-23.*
*2026-12-22, design-127: the template's own ADRs are `tadr-n`, flat in `docs/adr/template/`; an ADR names a `topic` (tadr-16).*
*2026-12-19, design-87: settings gain `places.pocs` and `checkProfiles` (S-4, S-12, S-17 off under `poc/`); `poc/` carries no status line and needs no hand map ([POC](../workflow/poc.md)).*

## 8. Docs

Every file is one kind. The kind decides the folder, the status values and who writes it.

| Kind | Folder | Status values | Written by |
|---|---|---|---|
| Request: one message of the owner, word for word | `records/requests/` | none: never changes | agents, once |
| Question: one question for the owner | `records/questions/` | open, answered, dropped | agents |
| Task: one piece of work | `records/tasks/` | open, claimed, blocked, done, dropped | agents and the owner |
| Session: what a session did, and where things stand | `records/sessions/` | none | agents |
| ADR: one decision and its reasons | `docs/adr/` | proposed, accepted, rejected, superseded | agents propose, the owner accepts |
| Rule: AGENTS.md, principles, conventions, workflow | the root, `docs/` | draft, proposed, accepted | agents; the owner accepts |
| Design: architecture, roadmap, spec, design, research | `docs/` | draft, proposed, accepted, research, stale, superseded | agents; the owner accepts |
| Contract: what one part promises another | `docs/contracts/`, then `contracts/` | draft, accepted, and a version | agents, contract first |
| Reference: small facts, each with its source and date | `docs/reference/` | none: each fact is dated | agents |
| List: an index, a map, the board, `status.md` | beside what it lists | generated | `just lists` |
| The owner's own: `human_review/` | as they are | none | the owner only |

A status: **draft** being written · **proposed** ready for the owner · **accepted** a change of meaning
needs the owner again · **research** facts and a recommendation, not a decision · **stale** out of date,
naming the task that rewrites it · **superseded** replaced, naming what replaced it, and kept.

## The status line

- A doc opens with its title and one italic status line: the status, the date, what it is for, the
  task, and links to what it rests on. A part of a split doc opens with "Part of" and a link to its
  `README.md` (S-5: a missing title fails, a doc's status line warns). Records and ADRs carry a YAML header instead ([headers](headers.md)), S-5 fails.
- A change of meaning adds its own dated line under the status line, `*<date>, <task>: what changed; who
  asked.*`, never editing another task's, so parallel tasks only add lines (2026-12-19, feat-111: was a
  clause on the status line). Three at most, a fourth drops the oldest; older ones in git, session log.

## Names, IDs and links

- Files and folders: lowercase kebab-case (S-3 warns; any name in a records place fails). A name says the topic, never the date, except a request
  and a session (`YYYY/MM/YYYY-MM-DD-<n>-<slug>.md`: the day's number, `n`, from 1, and the same name for a session and its request file). A task, question, requirement or ADR is
  `<id>-<slug>.md`, filed by the day it opened (an ADR by its `date`, `docs/adr/YYYY/MM/adr-<n>-<slug>.md`; the template's own, flat, `docs/adr/template/tadr-<n>-<slug>.md`). A split doc's folder keeps the doc's name; its index is `README.md`.
- IDs: `<word>-<n>`, lower case: a task's kind (`feat-102`), `question-n`, `req-n`, `adr-n`, `tadr-n`, `msg-YYYYMMDD-n`;
  `S-n` the checks. Old forms (`D-n`, `Q-n`, `RQ-n`, `ADR-nnnn`) are read, never written ([IDs](../../tools/repo/docs/contracts/repo/ids.md);
  2026-12-19, tadr-15: words, not letters). An ID is never reused or renumbered.
- A rule in AGENTS.md and a numbered heading keep their number, as an ID does: a new one goes at the
  end, and a dropped one stays, marked retired; a commit that renumbers AGENTS.md's rules says
  `Renumber: AGENTS.md` (S-9). A reference to one is a link whose text names "rule N" or "§N" (S-7, a warning).
- The first mention of an ID in a doc links to it. Records point at each other by ID in their headers,
  so a move never breaks them.
- A link is a relative path to a file. Link the file, not a heading: headings move when a doc is split.
- A source outside the repo is its full URL; in `reference/`, with the source's date.

## Writing

- The answer first, then the reasons, then the details. One topic per file.
- **Agent-facing docs and prompts telegraphic** (AGENTS.md, CLAUDE.md, READMEs and maps, `.claude/agents/`, [context.md](context.md)): key words only, no articles or filler; keep every rule, number, path, command, limit, link.
- Docs a person reads first (designs, ADRs, owner's questions): plain English, short sentences, active voice. A term is explained at first
  use, or links the [glossary](../reference/glossary.md).
- {{SPELLING: British or American}} spelling. Code names are spelled as their language spells them, in backticks.
- ISO dates (2026-11-30), never "today" or "last week". Numbers carry their units.
- People by name or role. Anyone whose pronouns are unknown is "they".
- A fact has a source. In `reference/` there are facts only: measured, documented and claimed are kept
  apart, and an opinion names whose it is.
- No emoji, except the state marks the generated task lists draw: 🔨 claimed, ❓ blocked.

## Quoting the owner

- Each chat message is a section of its session's request file, word for word with its typos, written before any work on it and
  never edited after ([workflow §1](../workflow/from-message-to-task.md)).
- Elsewhere, a short quote is in quotation marks and links to its message (`msg-YYYYMMDD-k`). A summary is never put
  in quotation marks.
- `human_review/` is the owner's own: read only. Any edit, even a cleanup, needs the owner's permission
  each time.

## Tables, diagrams and folder maps

- A table when the items share fields, a list when they do not, prose for reasons. Five columns at
  most, one idea per cell. Every diagram is mermaid, at most one per file. No pictures of text.
- **Every folder has one `README.md`**, short: what the folder is for in one or two lines, then one line
  per file and per sub-folder (S-8); people and agents read the same file. A folder in an area's `paths` may
  add an `AGENTS.md` of rules only and a one-line `CLAUDE.md`, `@AGENTS.md`, both in its map ([folder AGENTS.md](../../tools/repo/docs/contracts/repo/folder-agents.md);
  2026-12-19, design-81, the owner's 2026-12-18 interview: was none per folder). Other rules: root AGENTS.md or a role's
  list ([§10](context.md)). Exempt: the owner's folder, generated or ignored folders, folders in a code part's `src/` (file names map).

## Length, splitting and generated lists

- A doc holds one topic, aims under 100 lines and never passes 150 (S-4: over the aim warns only for an always-loaded file, `lengths.alwaysLoaded`; over the limit fails everywhere). A longer doc becomes a folder of the same name, cut at its headings by `just split`: a `README.md` with the status line, the
  short answer and a map, then one file per part. Numbered headings keep their numbers.
- Every index, map and board is generated from the files by `just lists`, committed, and opens with a
  line saying so. Nobody edits one by hand: the change that alters a file regenerates its lists, and
  `just check` fails on a stale one.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | One home per fact; quotes word for word; IDs never reused; the files are the truth; every kind has a folder and its status values | Only by an ADR the owner accepts |
| Settings | The lengths, the kinds' places and name patterns, the statuses, the exempt paths: [settings.yaml](settings.yaml) | One edit there, and a dated clause here |
| Growth | A new kind of file | A row in the kinds table and the settings; the check needs no new code |
