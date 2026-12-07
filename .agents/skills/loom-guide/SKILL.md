---
name: loom-guide
description: Say which loom skill to run now, from the state of the repository, and change nothing. Use when the user asks what to do next, which loom skill fits, or how to start.
license: MIT
metadata:
  internal: true
---

# loom-guide

Reads the repository and recommends the next command. Chat in the user's language. It writes no file and
starts no other skill.

## Read

1. `AGENTS.md`: does it hold a loom block (between `<!-- loom:start` and `<!-- loom:end -->`)? That
   means loom is set up.
2. `docs/ROADMAP.md`: each row's Work and any `Set aside:` note under Notes.
3. `docs/work/*/spec.md` and `interview.md`: the `status` of each work item, and an interview with no spec.
4. `docs/work/*/questions.md`: any row whose status is `open`.

## Choose

The first match wins:

| State | Recommend |
|---|---|
| no loom block in `AGENTS.md` | `loom-init` |
| a roadmap row with a `Set aside:` note | `loom-autopilot <Rn>` |
| a work item whose spec is `open` or `active`, or an interview with no spec | `loom-implement <id>` |
| a questions file with an `open` row | `loom-review-proposed` |
| a roadmap row whose Work is `none` | `loom-roadmap <Rn>` |
| a roadmap row whose Status is `done` | `loom-prune-roadmap` |
| none of these | `loom-interview` for a change to settle, or `loom-roadmap` to note plans |

Say in one line which state matched. Then give one recommended command and at most two alternatives, each
on its own line in a code block written for the harness in use: `/name` in Claude Code, `$name` in Codex,
`@name` in OpenCode. Useful alternatives: `loom-autopilot <order>` for an owner who leaves,
`loom-research` for one question that needs facts, and `loom-handoff` to stop and pass the work on.
Start none of them yourself.
