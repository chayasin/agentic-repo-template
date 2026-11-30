# Finding files, for people

*Part of [Finding files](README.md).*

## How a person finds a file

1. Open [AGENTS.md](../../../AGENTS.md) or the [README](../../../README.md): the map of the top folders.
2. Open the folder. Its `README.md` says in one screen what it holds, and lists every file with one line
   each.
3. Open the file. Its title and first line say what it is, its status and what it rests on; the answer
   comes first.

Three clicks from the top to any fact. No search box needed.

## What makes it work

| Rule | Where it is set | Kept by |
|---|---|---|
| Each folder has one job, named by the folder | The AGENTS.md map | S-1 |
| Every folder has one short `README.md` map of every file in it, read by people and agents alike | [conventions §8](../../conventions/docs.md) | S-8 |
| A name says the topic, in kebab-case | [conventions §8](../../conventions/docs.md) | S-3 |
| A doc opens with its title and status line, the answer first | [conventions §8](../../conventions/docs.md) | S-5 |
| A doc stays under 150 lines; a longer one becomes a folder with a map | [conventions §8](../../conventions/docs.md) | S-4 |
| Plain English, short sentences, one topic per file | [conventions §8](../../conventions/docs.md) | review |
| Code lives where [code structure](../code-structure.md) says | [code structure](../code-structure.md) | S-12, S-2 |
