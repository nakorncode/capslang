---
name: loom-review-proposed
description: Review every open proposed decision in one long summary that the user answers in chat. Keep a decision, change it, or revert the commits of its work item. Use when the user wants to review, confirm, change or undo proposed decisions left by an autopilot run.
license: MIT
metadata:
  internal: true
---

# loom-review-proposed

A `proposed` decision is one that an unattended run chose while it was less than 75 percent sure. It
stays in the decision table of the work item's `spec.md` as the record. The user confirms, changes or
reverts it here. Chat in the user's language; every file this skill writes is English.

## Find the rows

1. Read the decision table of each `docs/work/<id>/spec.md`. Take the rows whose Source column starts
   with `proposed`.
2. When `docs/work/<id>/questions.md` exists, read its table, with the columns `Decision | Work | Status`.
   The row there and the row in `spec.md` are the same decision. Skip a row whose status there is
   `reviewed` or `changed`. loom-implement writes this file when a work item with `proposed` rows
   closes, under autopilot too; this skill never creates it.
3. When no row is left, say so and stop.

## Summarize

Write one reply that holds every open row, as plain chat text, then end the turn and wait. The user
reads it and answers in chat, so open no interactive question form. A long reply is expected.

Group the rows by work item. Open each group with the work item id and two or three sentences on what
that item set out to do and how it ended, from its spec and `review.md`.

Number the rows `S1`, `S2` and so on, continuing across the groups. Each row has:

- what was decided, in plain words that a reader can follow without opening a file;
- why, from the Why column;
- what it affects today. Check the current files, and say when later work has overtaken the row or when
  it described a single step that has already happened;
- the commit that added it, found with
  `git log -S "<decision text>" --format=%h -- docs/work/<id>/spec.md`;
- your recommendation to keep, change or revert it, with the reason.

Close with how to answer: loose replies such as `keep all`, `S3 change: <new text>`, `S5 revert`, a
mix of these, or prose. A row the reply leaves out stays `proposed`.

## Apply the reply

Act on what the reply means. Ask in plain chat only about a row whose answer is unclear.

- **Keep:** set the row's Source in `spec.md` to `reviewed by the user, <YYYY-MM-DD>`. When
  `questions.md` exists, set the row's status there to `reviewed`.
- **Change:** put the new text in the decision row and set its Source to
  `changed by the user, <YYYY-MM-DD>`. When `questions.md` exists, set the row's status to `changed`.
  When the new decision needs work, name the row and offer a follow-up task file in `tasks/`; write it
  only on a yes.

Then run `node .loom/validate.mjs index`, so the owner page follows, and then `node .loom/validate.mjs check`.
Commit exactly the files you wrote, with `docs/work/INDEX.md` when it changed, as one commit,
`docs: record the review of proposed decisions`. When one of them already held uncommitted changes
before you wrote it, ask before committing. Report what each `S` number now says and the commit.

## Revert

A revert undoes the whole work item, not one row. For a row the reply marks for revert, list the
commits that would be reverted and ask for a yes. A revert runs only after the user says yes in that
turn. A yes given earlier does not count. Write no keep or change for any row of a work item that a row
marks for revert; settle the revert first. An earlier commit of this skill that edited the item's
`spec.md` can make a revert conflict; when it does, say so and offer to revert that commit first.

1. Read the `Commits` line in `docs/work/<id>/questions.md`: the work item's commit hashes, oldest first.
   When the file or the line is missing, ask the user for the list; never guess it from the folder
   history, because the code commits do not touch the work item folder.
2. Revert them newest first, one revert commit each, with `git revert --no-edit <hash>`. Resolve a
   conflict only when it is a text conflict in which the two sides change different lines or hunks,
   with no overlap, as when a later work item changed the roadmap row next to the reverted one; then
   `git add` the file. A conflict in the generated pages `docs/work/INDEX.md` and
   `docs/decisions/INDEX.md`, which later work items also change, is not merged by hand. Before
   `git revert --continue`, in this order: resolve and `git add` the other files; when this revert
   removes the item's `spec.md`, remove its `questions.md` with `git rm`, because the commit check
   runs now and refuses that file without a spec; run `node .loom/validate.mjs index` and `git add`
   the pages. Then run `git revert --continue`. When it answers that there is nothing to commit, the
   rebuilt pages already hold the result: run `git revert --skip` and go on with the next commit. Any
   other conflict, such as overlapping hunks, a binary file or a modified file that the other side
   deleted, stops the revert: report it and do not force through it.
3. When the work item folder no longer holds `spec.md` after the reverts, remove its `questions.md` with
   `git rm` when that file is still there: that file was committed after the listed commits, and the
   check refuses it without a spec. Run `node .loom/validate.mjs index`, so the owner page follows,
   then `node .loom/validate.mjs check`, and show the output. When `docs/work/INDEX.md` changed, commit
   it as `docs: refresh the owner page`. A removed `questions.md` goes into that commit, which is made
   for the removal alone when the page did not change.
4. Say which commits were reverted and which were skipped, and leave the row's status as it was.

Never push. Never open a pull request. Never run a revert on a work item the user did not name in the
turn that says yes.

## Writes

This skill writes only inside the work item folders it reads: `spec.md`, `questions.md` and a
follow-up task file in `tasks/` when the user asks for one. It writes no other file, except the generated owner page
`docs/work/INDEX.md`, which it regenerates with `node .loom/validate.mjs index`. It does not create
`questions.md`: loom-implement writes it when a work item with `proposed` rows closes, under autopilot too.

A revert is the exception: it changes what the reverted commits touched, including a conflict that the
Revert section lets it resolve, and both generated pages.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

While the summary waits for an answer, ask for the reply instead of recommending a command that would
repeat it. After applying a reply, recommend the first line when this turn wrote a follow-up task
file, and the second line otherwise:

```
/loom-implement <id>
/loom-roadmap
```
