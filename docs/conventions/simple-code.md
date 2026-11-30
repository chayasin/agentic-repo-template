# Conventions: simple code

*Part of [Conventions](README.md), §9: the owner's rules for code. Where the code goes:
[code structure](../design/code-structure.md). Built to last ([AGENTS.md rule 11](../../AGENTS.md)):
the last section says what is fixed and what is a setting.*

## 9. Simple code

| Rule | What it means | Check |
|---|---|---|
| **Short and clean** | A file does one job and stays short; a function does one thing and fits on a screen | S-17 for the file, clippy's `too-many-lines-threshold` for the function, at the numbers below |
| **Nothing too smart** | Plain, common code that a reader debugs and changes at once: early returns over nesting, named steps over chains, no metaprogramming, no clever types, no tricks to save a line | Clippy's `too-many-arguments-threshold` and `cognitive-complexity-threshold`, which also holds nesting depth, as Oxlint's `max-depth` is gone; review |
| **No comments: documentation instead** | Names, types and tests carry the meaning ([§3](code.md)). What needs explaining goes into the part's page under [code structure](../design/code-structure.md), never into the code | The comment check |
| **Less code is better code** | Before adding code, try deleting, reusing or using what the platform or the language gives. No code "for later", no option nobody asked for, no wrapper with one caller | Review; [§6](code.md) |
| **Flexible, easy to change and grow** | A value that may change is a setting in one place. A new feature is a new module beside the others, not an edit across many | Review |
| **Modular** | Each module has one job, a small entry file, and talks to others only through it. The arrows between parts point one way | S-12 |
| **The main modules are standard** | The entry points use only the language's and the framework's standard ways, so the owner can review and change them without a guide | The owner's review |
| **Reuse: look first** | Before writing a function, search for one that does it (`just symbol`, `just find`); extend it if it is close. Two copies of the same logic are a bug | [Workflow §2](../workflow/from-message-to-task.md), step 4; review |
| **Structured properly** | Every file sits where [code structure](../design/code-structure.md) says it goes; a new kind of file gets a row there first | The structure check |

## The numbers

| Limit | Value |
|---|---|
| Lines in a source file | 200 |
| Lines in a function | 40 |
| Parameters of a function | 4; more travel as one object |
| Depth of nested blocks | 3 |
| Complexity of a function | 10 |

A test file may be longer, up to 400 lines, since each test is short and stands alone.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | The rules in the first table; no comments; one copy of each piece of logic | Only by the owner, with a dated clause in the status line |
| Settings | The numbers above, kept in `fileLines` in [settings.yaml](settings.yaml) and in `clippy.toml` (a project adds its language's lint config) | One edit there and here, in the same change |
| Growth | A new rule: a row in the first table with its check. A rule with no check is a gap, listed until a check exists | The change itself, reviewed |
