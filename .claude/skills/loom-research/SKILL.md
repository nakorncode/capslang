---
name: loom-research
description: Investigate one question against primary sources and save a research record in the repository. Use when a decision waits on facts, API or tool behaviour, or a comparison of options.
license: MIT
metadata:
  internal: true
---

# loom-research

One question per record. Chat in the user's language; the record is English.

Adapted from mattpocock/skills (MIT).

1. State the question and the decision waiting on it. Check `docs/research/` for a current record
   that already answers it.
2. Gather from primary sources: official documentation, source code, a command you run. A sub-agent
   may do the reading. Pick it in this order: first an agent profile or role that the user or the
   repository has configured in the harness and that fits research (a configured profile comes first);
   otherwise a general sub-agent with its role stated in the prompt. Read a source small enough to
   finish directly without one. When the harness can run a sub-agent in the background, start the
   reading there and go on with other work; write the record when its report arrives. A harness that
   cannot reads in the foreground.
3. Write `docs/research/<YYYYMMDD-HHmm-slug>.md` from `templates/research.md` beside this file. Done
   when every finding is `verified` with its source, or `unverified` with what would settle it, and
   the answer claims no more than the verified findings support; with the report still pending, the
   check waits for it.
4. When it replaces an older record, restate in the new one what still holds and delete the older file
   in the same commit; never leave a `superseded` record behind.
5. Run `node .loom/validate.mjs check`, and report the answer in a few lines with the file path.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

Recommend the skill whose decision was waiting, usually `loom-interview <id>` or `loom-spec <id>`.
