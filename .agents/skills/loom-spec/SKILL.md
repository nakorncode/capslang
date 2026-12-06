---
name: loom-spec
description: Write a work item's spec and task files from settled decisions, and record decisions that bind later work. Use when the user asks for a spec, a task breakdown, or to record or replace a decision.
license: MIT
metadata:
  internal: true
---

# loom-spec

Turn what is settled into documents. Templates are in `templates/` beside this file. Documents are
English; chat in the user's language.

Adapted from mattpocock/skills (MIT).

## 1. Gather

Use the work item's `interview.md` and the conversation. When `docs/decisions/INDEX.md` exists, read
the decisions in force for the area you touch. List anything still undecided.

Write every document with the terms of `GLOSSARY.md` when it exists. Keep the file as the Glossary
section of `../loom-interview/SKILL.md` says: a term that is unclear or used against its meaning is a
choice to weigh as below, and a settled term is written into the file at once.

Weigh each choice the user has not made. The rule depends on whether the work item has an
`interview.md`.

With an `interview.md`, the owner settles the toss-ups. When you are at least 75 percent sure of your
recommendation, decide it and give it the source `assistant`; it needs no later review. When you are
less sure, ask it: put every such choice into one round of plain chat text, in the round format of
`../loom-interview/SKILL.md` with `S1`, `S2` in place of `Q1`, each with a recommendation, then end the
turn and wait. Record each answer with the user's words and the date as its source. Send the user to
`loom-interview` instead when the choices form a tree.

Without an `interview.md`, the interview is optional, and skipping it hands the choices to you. Ask
nothing. When you are at least 75 percent sure of your recommendation, decide it and give it the
source `assistant`. When you are less sure, decide it with your recommendation and give it a source
that starts with `proposed`, such as `proposed by assistant`. Do not send the user to `loom-interview`,
and do not stop: the run goes on. The Why column of a `proposed` row says why the choice was unsure and
what it costs if it is wrong.

Serious matters still stop such a run, and you ask them in one plain chat round, then end the turn and
wait: loss that reverting cannot restore, spending money, secrets or credentials, sending anything
outside the machine, and changing files outside the repository.

A caller that runs without the user, such as `loom-autopilot`, states how to record such a choice in
place of asking.

## 2. Spec

Write `docs/work/<id>/spec.md` from `templates/spec.md`, reusing the interview's folder. To create the
folder and the file, run `node ../loom-implement/scripts/loom.mjs create item <slug>` (the path is
relative to this file); it fills the id `YYYYMMDD-HHmm-<slug>` and the time. Done when every decision names its source, every acceptance item can be
checked, and the text holds no code blocks or source paths. An acceptance item may name a command
inline. The template headings and the word limits of a spec and a task are advice: the check only prints a
notice when a document lacks a heading, repeats or reorders one, or runs over its limit.

Size the spec to the order. A small order gets a short spec with a few decisions and acceptance items.
A larger order gets the full spec. Every order still gets a work item folder, with the same files as a
larger one; `create` makes them in one call and closing trims them.

An order is small when it has one task that owns at most three paths, no decision with a source starting
with `proposed`, and no change to auth, data handling, migrations or payments. Say in the spec which size
it judged and which implementer it sized for, and lower these limits for a weaker implementer. The harness
picks the model and the agent profile; the spec names none.

## 3. Tasks

Write one file per task in `tasks/NN-slug.md` from `templates/task.md`, numbered from `01`; run
`node ../loom-implement/scripts/loom.mjs create task <id> <slug>` to number and create each one. A small
order gets one task. Tasks that are unblocked and own separate paths may run in parallel, as
`../loom-implement/SKILL.md` describes.

- Each task is a narrow, complete slice that one session can finish and verify.
- Write a code task so that no design is left to the implementer: name the functions or commands to add, the cases to cover, the files, and one example of the expected output. An implementer spends most of its output on reasoning, not on code, and a task that leaves a design open usually costs several times one that names the cases.
- A code task that would add more than about 150 lines is split into tasks that own separate files, so that they run side by side (up to three at once); the order is then no longer small.
- `blocked_by` lists task numbers; the graph has no cycle.
- Open tasks never own the same path or a folder containing another's path.
- `verify` is one command line, unquoted, that fails now and passes when the task is done. Name the
  test file or the expected result, because a test runner that finds no tests also exits 0. Name only
  the test files this task adds or changes: regressions are the review's full run, so an older file
  re-run by every task is time spent twice. Write `none` instead of a command for a task that changes only
  text or configuration, and for a task whose test run costs more than the task is worth: the action
  script then runs nothing, and the review's full check of the repository proves it. A task with
  `test_first: true` needs a command.
- `test_first: true` in a task's frontmatter means a test can be written first, as for a fix or a new
  behaviour: the implementer records a failing run before the change and a passing run after it. Leave
  it `false` for a task that changes only text or configuration.
- Every spec acceptance item is covered by some task.

## 4. Decisions that outlive the work item

A choice that another work item would have to respect or reopen gets `docs/decisions/<YYYYMMDD-HHmm-slug>.md` from
`templates/decision.md`, made with `node ../loom-implement/scripts/loom.mjs create decision <slug> --work <id>`, and the spec row names it as source instead of repeating it. To replace a
decision, write the successor so that it restates everything of the old one that still binds, and delete
the old file in the same commit; never mark a record `superseded` and leave it behind. Then run
`node .loom/validate.mjs index`.

## 5. Activate

When nothing is left undecided, set the work item `status: active`; no separate approval is needed.
When `docs/ROADMAP.md` exists, run `node .loom/validate.mjs roadmap` first. Then run
`node .loom/validate.mjs check` and fix every problem. An undecided question keeps it `open`:
write it under the spec's "Risks and unverified facts" section as a line starting with `undecided:`,
then ask it; remove the line once answered. In a run without an interview only a serious matter can
stay undecided; every other choice is decided with the source `assistant` or a source starting with
`proposed`.

Called from `loom-implement`, which writes the spec when a work item has none: return to that skill now. Otherwise summarize the spec and
tasks, and list for information the decisions with the source `assistant` and every decision with a
source starting with `proposed`.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

Unless called from `loom-implement`, recommend `loom-implement <id>`. Alternatives are
`loom-interview <id>` when a decision should be reopened, and `loom-review-proposed <id>` when the
spec holds `proposed` rows. Use at most two alternatives in all.
