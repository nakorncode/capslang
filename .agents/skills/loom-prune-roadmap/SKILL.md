---
name: loom-prune-roadmap
description: Prune docs/ROADMAP.md of finished rows, emptied sections and notes that only tell a finished story, keeping every open idea. Use when the user wants to clean up, trim or prune the roadmap, or when it holds done rows.
license: MIT
metadata:
  internal: true
---

# loom-prune-roadmap

The roadmap is a notebook of what may come next. Finished work has its report, and git history keeps every
removed row, so this skill removes without asking. Chat in the user's language; the roadmap is English.

## Prune

Run `node .loom/validate.mjs roadmap` first, so that the Status of every row follows its work item. Read
`docs/ROADMAP.md` and the shape rules of `../loom-roadmap/SKILL.md`. When the roadmap is missing or no row
is `done` or `dropped`, say so and stop. Otherwise work in this order:

1. Choose the rows to remove. Remove each row whose Status is `done` or `dropped`. A row of any other
   status stays, whatever its age. Only list them now.
2. Read the note of each listed row, under `## Notes`. An open idea in it, such as a measured result to try
   again or a fact a kept row depends on, moves into the note of the kept row it belongs to, the row whose
   subject it concerns, written for that row. When no kept row fits the idea, take that row off the list:
   it stays with its note, and you say so.
3. Remove the listed rows, and with each its `### R<n>` heading and note. Every idea that did not move is
   gone with its note.
4. Remove each phase section left with no rows, heading and table together.
5. Reword each sentence of a kept note that names a removed row, so that it names none.
6. Keep `Highest id used` as it is. Ids are never reused or renumbered.

A note under `## Notes` needs a `### R<n>` heading of a row that remains.

## Close

Run `node .loom/validate.mjs roadmap`, then `node .loom/validate.mjs index`, then
`node .loom/validate.mjs check`, and fix what the check reports. Commit `docs/ROADMAP.md` as
`docs: prune the roadmap`, with `docs/work/INDEX.md` in the same commit when `index` changed it.

Tell the user, in a few lines, which rows and sections were removed, which ideas moved and where, and
which done rows stayed and why.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Start none of them yourself.

Recommend `loom-roadmap` to note or order the plans that remain, and `loom-guide` when the user does not
know what to do next.
