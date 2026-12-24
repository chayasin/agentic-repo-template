# Contract: a POC card

*Status: draft, version 0.1, 2026-12-18, task D-75. Contract 4 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the track: [tracks](../../../../../docs/design/adaptive/tracks.md),
[research](../../../../../docs/design/adaptive/research/poc-track.md). Shared rules: [README](README.md). Schema:
[repo-poc.json](../../../contracts/repo-poc.json).*

A POC answers one question with code, fenced in `poc/`. Its card is the folder's `README.md`: a header
the tools read, and seven sections a person reads. The card outlives the code: at the verdict the code
goes, and the card keeps the commit that had it, the numbers and the ideas that failed.

| | |
|---|---|
| Written by | The `poc` task's agents, by its kind's steps ([kind](kind.md)): the shaper (question, measure, appetite, `expires`), the builders (Tried, Result), the judge, which built nothing (`state`, Verdict, `promotes`), the closer (`code`) |
| Read by | The structure check (B5: the card, the fence, the expiry warning); the judge; `just lists` (`poc/README.md`, generated once a card exists); `just find`, after the code is gone |
| Place | `poc/<task id>-<slug>/README.md`, the `poc` place (contract 13); the task's ID and slug ([IDs](ids.md)) |

## The folder

| Entry | What | Rule |
|---|---|---|
| `README.md` | The card | Required |
| `run` | One command that reproduces `results/` | Required from the first attempt on; the judge runs it, `just check` never does. After the close it runs only at the `code` commit: `src/` is gone |
| `src/` | The code | Removed by the close; nothing outside `poc/` imports it (S-25; 2026-12-19, design-81: was S-12) |
| `inputs/` | Fixed inputs | Never edited after the first attempt; no secret, no real user data |
| `results/` | The numbers, as data | Written by `run` |
| `attempts/<a>.md` | One file an attempt, `a`, `b`, …: what was tried, the result, why it failed | One a builder |

Nothing else at the top of the folder. Code-shape checks (S-17, code structure, tests) are off here by
the settings' profile (contract 13), never by the kind ([kind](kind.md)); every hard rule holds.

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `task` | `taskWordId` | yes | The `poc` task; the folder's name starts with it |
| `state` | `running`, `adopted`, `adapted`, `dropped`, `inconclusive` | yes | `running` until the verdict; the others are the verdict |
| `appetite` | integer, 1 to 10 | yes | Sessions it may take: the time is fixed, the scope is not. More is a new POC, not a POC |
| `expires` | `date` | yes | The verdict is due by then; `running` after it warns |
| `measure` | one line, at most 300 characters | yes | The pass line, set before any code: what `run` must show |
| `code` | `commit`, full | no; absent while `running` | The last commit on `main` with `src/`, written by the close; `just find` reaches the code through it |
| `promotes` | list of `taskWordId`, one or more | when `adopted` or `adapted`; absent while `running` and when `dropped` | The tasks that carry it on: the feature tasks, an ADR's task; for `inconclusive`, the reshaped POC |

`promotes` is the one home of the link; a promoted task need not name the POC back. The question and
the measure **freeze at the first attempt**: a later change is a dated line in `## Measure` (or
`## Question`), which the judge reads, and the header's `measure` takes the new line.

## The sections

Under the title, `# <task> — <title>`, in this order, each a `##` heading:

1. **Question**: one sentence, ending `?`.
2. **Measure**: how `run`'s output is read against the pass line; what fails; then any dated change,
   `- YYYY-MM-DD: <old> → <new>, because <why>`.
3. **Appetite**: why this much time; what is cut first if it runs short.
4. **Tried**: one line an attempt, linking `attempts/<a>.md`.
5. **Result**: the numbers against the measure, linking `results/`.
6. **Verdict**: `none yet` while `running`; then the state's word first, why against the measure, and
   the commit the judge reran.
7. **Rejected ideas**: one line each, with why; kept when dropped, so nobody tries it again blind.

## Invalid

The schema refuses (a case each in [repo-poc.cases.tsv](../../../contracts/repo-poc.cases.tsv)):

| Case | Example |
|---|---|
| `missing-measure`, `missing-expires` | no `measure`; no `expires` |
| `task-a-letter`, `unknown-state` | `task: D-59`; `state: passed` |
| `appetite-zero`, `appetite-too-big`, `appetite-words` | `0`; `12`; `two days` |
| `measure-two-lines` | pass and fail in the header: fail goes in the section |
| `running-with-code`, `running-with-promotes` | a verdict's fields before the verdict |
| `adopted-without-promotes`, `dropped-with-promotes` | adopted with nothing to carry it; dropped with something |
| `code-short-sha`, `unknown-field` | `31b8557`; `paths: [poc/]` |

The check refuses: the folder not `<task>-<slug>`; a `task` that is no task, or not of kind `poc`; a
section missing or out of order; an entry not in the table above; `src/` present with `code` set, or
absent with no `code` once not `running`; a `code` that is not a full commit on `main` holding `src/`; `run` missing once an attempt exists; `inputs/` or the
measure changed after the first attempt with no dated line; a `promotes` task that does not exist. It
warns: `running` past `expires`.

A history without the `code` commit fails the check. In a fresh copy the cards are the source project's:
remove `poc/`. In a shallow clone: `git fetch --unshallow`.

## Example

The example [repo-poc.example.json](../../../contracts/repo-poc.example.json) is the
header of `poc/poc-59-retro-by-hand/README.md`, D-59's miner as P1 will rebuild it; the same card after
the verdict and the close, the case `adopted` in [repo-poc.cases.tsv](../../../contracts/repo-poc.cases.tsv).

```markdown
---
task: poc-59
state: running
appetite: 2
expires: 2026-12-22
measure: "The miner finds at least 8 of the 10 themes a person found by hand in inputs/notes/, with no more than 3 false ones"
---
# poc-59 — Retro by hand: can a script find the themes in review notes?

## Question

Can a script find, in a repo's review notes, the themes a person finds by hand?
```

## The views

```sql
CREATE VIEW pocs AS
WITH c AS (
  SELECT f.path AS path,
    MAX(CASE WHEN x.key = 'task' THEN x.value END) AS task,
    MAX(CASE WHEN x.key = 'state' THEN x.value END) AS state,
    MAX(CASE WHEN x.key = 'appetite' THEN x.value END) AS appetite,
    MAX(CASE WHEN x.key = 'expires' THEN x.value END) AS expires,
    MAX(CASE WHEN x.key = 'measure' THEN x.value END) AS measure,
    MAX(CASE WHEN x.key = 'code' THEN x.value END) AS code
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'poc'
  GROUP BY f.path
)
SELECT CAST(task AS TEXT) AS task, CAST(state AS TEXT) AS state,
  CAST(appetite AS INTEGER) AS appetite, CAST(expires AS TEXT) AS expires,
  CAST(measure AS TEXT) AS measure, CAST(code AS TEXT) AS code,
  CAST(substr(path, 1, length(path) - length('README.md')) AS TEXT) AS folder,
  CAST(path AS TEXT) AS path
FROM c;

CREATE VIEW poc_promotes AS
SELECT p.task AS poc, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS task
FROM pocs p JOIN fields x ON x.path = p.path AND x.key = 'promotes';

CREATE VIEW poc_sections AS
SELECT p.task AS poc, CAST(s.heading AS TEXT) AS heading, CAST(s.line AS INTEGER) AS line
FROM pocs p JOIN sections s ON s.path = p.path
WHERE s.heading NOT LIKE p.task || ' — %';
```

Due: `SELECT task FROM pocs WHERE state = 'running' AND expires < date('now')`. A missing section is
the seven names, `VALUES ('Question'), …`, less `poc_sections`. `poc/README.md` is
`pocs` joined to the card's Question section.

## Changes

- 0.1, 2026-12-18, D-75: first draft, from the research's header; `appetite` in sessions, 1 to 10;
  `promotes` the one home of the link (tracks.md had the tasks name the POC in `from:`).
- 2026-12-24, fix-132: the check refuses a `code` not on `main` or without `src/`; `run` after the close runs at `code`.
