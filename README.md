# agentic-repo-template

**A repo starter for AI-agent-driven development.** Coding agents (Claude Code, Codex, Cursor) and
people work in the same repo: every rule, decision, task and message lives in files, checked by one
fast Rust tool, so a hundred agent sessions don't drift.

```bash
gh repo create my-project --private --clone --template chayasin/agentic-repo-template
```

## What you get

- **One `AGENTS.md`** every agent reads first, short and telegraphic; `CLAUDE.md` imports it.
- **Records as files, not chat:** the owner's messages captured word for word by a Claude Code hook;
  tasks, questions, sessions and requirements, each one file with a header; every list generated.
- **Requirements that change their mind:** "add the button, then drop it" is one record with an
  append-only history, and dropping it opens undo tasks for the work already done.
- **A structure check** (S-1 to S-17): links, maps, names, lengths, headers, no code comments, records
  never edited, the owner's folder untouched, import directions.
- **Search for agents:** `just find` (SQLite FTS5; English stemmed, Thai by trigrams), `just related`,
  `just symbol`, `just context <task> <role>` for a task's whole brief in one call.
- **A workflow for many agents at once:** trunk-based, one branch and worktree per task,
  `just start` → build → `just review` (approval tied to the exact commit) → `just land` (squashed),
  `just next` for the queue; records written on `main` under an OS file lock.
- **Releases by tag:** `vX.Y.Z-rc.N` to uat, `vX.Y.Z` to prod, hotfixes from `release/X.Y`.
- **Fast at scale:** measured at a synthetic year (about 25,000 files): `just find` under 50 ms; the
  structure check is held to a 150 ms budget ([the tools in Rust](docs/design/tools-in-rust.md)).
- **Stack-free product:** the template's tools are Rust; your product picks its own stack, fastest
  first ([choosing the stack](docs/design/choosing-the-stack.md)).

Needs [Rust](https://rustup.rs) and [just](https://just.systems). MIT licensed.

## Starting a project from this template

Task [D-1](records/tasks/2026/11/design-1-fill-in-the-template.md) walks through. Short:

1. **Copy**, no history: `gh repo create <name> --private --clone --template chayasin/agentic-repo-template`, or copy folder, `git init -b main`.
2. **Set up:** install [Rust](https://rustup.rs), [just](https://just.systems); `just setup` (tools, `commit-msg` hook running `just check`).
3. **Placeholders:** `grep -rn '{{' AGENTS.md README.md docs human_review`. Each `{{…}}` says what goes there.
4. **Settings:** [docs/conventions/settings.yaml](docs/conventions/settings.yaml): milestones and letters, root files, parts and imports, owner's paths.
5. **Idea:** write [human_review/initialize_scope.md](human_review/initialize_scope.md), own words; agents read only. A commit touching `human_review/` carries `Owner-Approved: <who, or the request>` (S-10); step 6 makes the first.
6. **Start:** first commit: `git add -A`, message with `Owner-Approved: <who, or the request>` (S-10); then `just session first "the first session"` (commits itself, with a placeholder `## Now`); edit `## Now`, `just lists`, `just check`, `git commit -am "records: first Now"`.
7. **Optional, Claude Code:** `.claude/settings.local.json`; add its path to `.git/info/exclude`:

   ```json
   {
     "env": { "CLAUDE_AUTOCOMPACT_PCT_OVERRIDE": "50" },
     "syncClaudeAiSkills": false,
     "syncClaudeAiPlugins": false,
     "disableClaudeAiConnectors": true
   }
   ```

8. **Language.** [conventions](docs/conventions/README.md) neutral. Add language rules as conventions file, checks to `justfile`; [choosing the stack](docs/design/choosing-the-stack.md), fastest first. Repo tools Rust always ([tadr-8](docs/adr/template/tadr-8-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md)).

When D-1 is done: replace this README's template sections (above and this one) with the project's
title, one line on what it does, and its status.

## Layout

```
AGENTS.md          rules (CLAUDE.md imports)
human_review/      owner's; agents read only
docs/              status, principles, architecture, roadmap
  conventions/     how written; settings.yaml values
  workflow/        owner message to main
  adr/ design/ reference/
records/           one file per record; lists generated
  requests/ questions/ tasks/ sessions/
tools/repo/        the one Rust tool: index, checks, record and branch commands
```

## Commands

| Command | Does |
|---|---|
| `just check` | Types, lint, format, no comments, tests, structure; before each commit |
| `just find "<words>"`, `just related <path or ID>`, `just symbol <name>` | Index search |
| `just request` | Record owner message verbatim (hook does each chat message); refuses words identical to one of the last few unless `--again` |
| `just ask "<title>" < body` (body on stdin), `just answer …` | Question; answer |
| `just task M1 "<title>" --kind <kind> [--body] [--claim\|--done "<result>"]`, `just done <ID> "<result>"` | Open (brief on stdin, claimed or done in the same commit); close a task that lands nothing |
| `just flow [<knob>]` | The active flow profile: how much checking a task gets |
| `just adr "<title>" --topic <topic>` | Next ADR, proposed |
| `just review <ID> <verdict> [notes]`, `just reapprove <ID> "<why>"`, `just abandon <ID>` | Record a review; carry an approval over a rebase that changed nothing of the work; free a dead agent's task, keep its branch |
| `just context <ID> [role]`, `just next [n]` | Reading list for a task; next open tasks |
| `just want`, `just change`, `just drop`, `just req <req-n>`, `just reqs` | Requirements ledger ([requirements](docs/design/requirements.md)) |
| `just test`, `just index` | Run the tests; refresh the index |
| `just session <slug> "<title>"` | Session; `## Now` feeds `docs/status.md` |
| `just lists` | Regenerate lists, `docs/status.md` |
| `just move <from> <to>`, `just split <doc>` | Move file; split long doc; links rewritten |
| `just commit <message file>` | Checks, commit |
| `just start <ID>`, `just land <ID> "<result>"` | Task branch in own worktree; land squashed on `main`, close task |
| `just release <X.Y.Z[-rc.N]>`, `just hotfix <ID> <X.Y>`, `just branches` | Tag (rc = uat); fix shipped version; list branches, health |
