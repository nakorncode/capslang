---
name: loom-handoff
description: Save a handoff record so another session or person can continue the work. Use when the user wants to hand off, pause, wrap up a long session, move work to a fresh context, or pick a handoff record up.
license: MIT
metadata:
  internal: true
---

# loom-handoff

The reader has only the repository and this record. Chat in the user's language; the record is
English.

Adapted from mattpocock/skills (MIT).

1. Write `docs/handoff/<YYYYMMDD-HHmm-slug>.md` from `templates/handoff.md` beside this file.
2. Link to specs, tasks, decisions and commits instead of retelling them. Record what exists nowhere
   else: where things stand, what was tried, what was checked and how, and the next action.
3. Fill `## Recheck` with the commands or reads that show the State still holds, one per line: the
   branch and its last commit, the check command, the file a claim rests on. The reader runs them first.
4. Leave out secrets, personal data and paths that exist only on this machine; the file is committed.
5. Delete earlier `active` records for the same work in the same commit, after copying what still holds
   into this one; never leave a `superseded` record behind.
6. Run `node .loom/validate.mjs check`, ask whether to commit, and give the user the file path to
   pass to the next session.

## Picking a record up

Given the path of a record, read it, then run its Recheck lines before anything else. Say what differs from
the State, such as a moved branch, a missing commit or a failing check. Start from the Next step only when
nothing differs, or when the owner agrees to the state as it now is; with no owner present, stop and report the differences.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

Recommend what to type in the next session, with the record's path, for example
`loom-implement <id>`.
