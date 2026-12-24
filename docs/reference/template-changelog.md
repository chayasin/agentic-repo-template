# Template changelog

*What changed in the template, newest first, by its tags in the public repo
(`chayasin/agentic-repo-template`). A project made from the template started from the newest version
listed here. A project's own releases are its own tags, with notes by `just release`
([workflow §10](../workflow/branches.md)).*

## v0.3.0 — 2026-12-24

From v0.2.0: the steps are in `docs/migrations/0.3.0.md` of the public repo, at the tag `v0.3.0`.

**Changed**

- An `Owner-Approved:` line is refused when the message it names is an agent's or system text, or holds
  no words of the owner's. The owner sends the approval again as a plain message.
- `just adr` refuses in a shallow clone, where it cannot tell the template from a project: run
  `git fetch --unshallow` first.
- An ADR may link one it replaced without a warning. An ADR number with a leading zero is refused.
- A closed POC card's `code` is a full commit hash on `main`; a copy with a fresh history leaves out `poc/`.
- A task's `from` must name a message on record or a retro; a retro cannot become a goal.

**Added**

- `just task --from <ID>`: the retro or message a task came from. `docs/status.md` shows what the last
  retro led to.
- Two brief lines for builders: after a rule changes, fix every doc that states it; keep scratch files in
  a folder of your own.

**Removed**

- The setting `adrs.aim`. A project whose `docs/conventions/settings.yaml` still holds it fails
  `just check` until that line is deleted.

## v0.2.0 — 2026-12-24

The first tagged version. For fresh copies: no upgrade path from an earlier copy.

**Changed**

- Records are filed by the day they opened, in `YYYY/MM/` folders; IDs are kind words: `feat-102`,
  `question-7`, `req-12`.
- The template's own ADRs are `tadr-1` to `tadr-16`, in `docs/adr/template/`; a project's own start at
  `adr-1`, so the numbers never clash.

**Added**

- Task kinds, roles, areas and history chapters: one file each, with a contract; agent files are
  generated from the role files. A lesson is a tagged line in a role or kind file.
- Tasks form a tree, milestone, goal, task; `just progress` shows where it stands and what is left.
- Flow profiles: one setting trades speed against checking (`just flow`).
- POC and retro tracks, each with its steps; a POC card has a contract.
- `tools/publish.sh` makes the public copy, and stops on a name that must not be published.

**Fixed**

- An agent's message in a known harness form is no longer filed as the owner's.

## Before tags

| Date | Commit | What |
|---|---|---|
| 2026-12-18 | 800733d | Fixes from a second project: lands one at a time, the reviewer never lands, `just reapprove`, JSON Schema contracts, a machine-wide gate for Rust builds |
| 2026-12-09 | 505577d | Seventeen fixes to the repo tool, found by a project made from the template |
| 2026-11-30 | 0d80208 | First public version |
