---
name: loom-autopilot
description: Take an order, roadmap rows or a work item id and run it unattended, for an owner who leaves. Use when the user wants work done without staying to answer questions, or wants a run that was left to continue.
license: MIT
metadata:
  internal: true
---

# loom-autopilot

Runs one order, or the roadmap rows and work item ids the user names, through spec, implementation,
review and close, with no interview round. The run decides open questions itself. It asks about
nothing except the serious matters of section 8. Chat in the user's language; documents are English.

The steps of `../loom-spec/SKILL.md` and `../loom-implement/SKILL.md` apply. This skill does not copy
them. The overrides are in section 3, and the set-aside rule is in section 8.

## 0. Start

Before the first row starts, print this goal line and tell the user to type it, so that the goal judge
has a condition to read:

`/goal every named row is done or blocked, or the status line shows a stop, or stop after <N> turns`

N is 40 times the number of rows: `N = 40 x rows`. For one row, N is 40. An order counts as one row,
and its row is added first (section 2). The goal judge reads the conversation, not the repository, so
every turn prints the status line of section 7.

For a harness other than Claude Code, point to `references/long-runs.md` beside this file. It gives
each harness's way to keep a run going, its permission setting, its bound and its resume command.

In the default mode, also say that full mode exists: `loom-autopilot full <order or ids>` decides every
choice and leaves nothing to review afterwards.

## 1. Input

Read the arguments in this order:

1. The word `full`, when it is among the arguments, selects full mode. It is not part of the order or of
   the ids.
2. When every other argument is a roadmap row id (`R<n>`) or a work item id, they are ids. Run them in
   the order given. Run no other row.
3. Otherwise all the other arguments, taken as a whole, are one order in plain words. Do not split them.
4. With no other argument, or when the target is unclear, run nothing. List every remaining row of
   `docs/ROADMAP.md`, those not started and those deferred, with its phase and item. Say that a deferred
   row cannot run until the user takes it up again. Recommend which rows to run and in what order, with
   the reason, and wait for the answer.

Never pick rows yourself.

## Full mode

Full mode differs in one thing: it marks no decision `proposed`. Every choice gets the source
`assistant`, including the ones the run is unsure of. Because no row is `proposed`, it writes no
`questions.md`. The serious matters of section 8 still stop it.

## 2. Preflight

1. The main checkout must be on the default branch, found as `../loom-implement/SKILL.md` section 5
   says. Otherwise stop.
2. Run `node .loom/validate.mjs roadmap`. Stop when it fails.
3. Read the `finish` value as `../loom-implement/SKILL.md` section 5 describes. Never change
   `.loom/config.json`. A single order or a single id runs under any of the four values. For several ids
   the value must be `commit-branch-merge` or `commit-branch-merge-push`. Otherwise name the value and
   ask the user for a merging value for this run, or for one id at a time. An unknown value stops the
   run and asks, as loom-implement says.
4. Run `git status`. Record the paths that hold uncommitted changes. These are the user's changes, except
   the documents of a work item that this run continues, which are its own. Section 8 covers the user's
   changes on owned paths.
5. Resolve each id:
   - A row whose Status is `deferred` or `dropped`, or whose Work is `deferred` or `dropped`, is refused.
     A refused row ends the start: name the refused rows and ask the user which rows to run.
   - A row whose Work is `none` is new, unless its Notes hold a `Set aside:` line, or a `loom/*` branch's
     `docs/ROADMAP.md` gives the row a work item id. Then that work item is continued (section 9).
   - A work item id, or a row whose Work is one, is read from its folder. A spec with `status: done` is
     reported as done and skipped. Any other stage is continued (section 9). A folder with an
     `interview.md` and no `spec.md` is continued by writing the spec from the interview.
6. For an order, add its row, and for an id with no row, add one too. Put it under `## Orders`, with the
   table `ID | Item | Work | Status`. When the section is missing, add it before `## Not doing`, or before
   `## Notes` when that is missing too. When `docs/ROADMAP.md` is missing, create it from
   `../loom-roadmap/templates/roadmap.md`, with its example phase, example rows and example note removed
   (a note that names no row fails the check) and `Highest id used` set to `R0`. The id follows the rule of `../loom-roadmap/SKILL.md`: `R<n>`, one higher than
   `Highest id used`, which is then updated. The Item is the order in one line. The Work is `none`, or
   the work item id for an id whose folder is on the default branch. The Status is `not started`. Run
   `node .loom/validate.mjs roadmap`, stage `docs/ROADMAP.md` alone and commit it alone on the default
   branch, as `docs: add roadmap row <Rn>`. Do this before the item starts, in every finish value. When
   `docs/ROADMAP.md` already holds uncommitted changes that this run did not make, stop and ask.

## 3. Per item

Do these for each row, one at a time, in the given order. Before a row starts, check that it does not
depend on a set-aside row (section 8).

1. A new row: create `docs/work/<id>/` with the id `YYYYMMDD-HHmm-<slug>`. The row's Item text is the
   problem statement for `spec.md`. An existing `interview.md` is read, and its answers are taken as
   settled.
2. Write `spec.md` and the task files with the templates of `../loom-spec/`, following its sections 1 to 5.
   Size them to the order, as its section 2 and section 3 say.
3. Overrides. They apply to the whole item and replace the asking in loom-spec and loom-implement:
   - No interview round. The run never invokes `loom-interview` and asks nothing about a choice.
     Open questions in an `interview.md` are decided by the run.
   - Every choice is a row of the decision table, with the reason in the Why column. The spec never gets
     an `undecided:` line, because `loom-implement` stops on that line.
   - In the default mode, a choice the run is at least 75 percent sure of gets the source `assistant`.
     A less sure one, a real toss-up between options, gets a source starting with `proposed`.
   - In full mode, every choice gets the source `assistant`.
   - The finish value is the one checked in section 2. The run does not rebase a moved default branch,
     except as section 9 allows.
4. Set the row's Work in `docs/ROADMAP.md` to the work item id, and run `node .loom/validate.mjs roadmap`.
5. Follow `../loom-implement/SKILL.md`: section 1 to open the item, section 2 to pick tasks, section 3 to
   work each task and section 4 to review. A blocked task is set aside under section 8 and does not stop
   the run.
6. Close and finish the item as section 5 says, then start the next row.

## 4. Subagents

Subagents follow the Agents section of `../loom-implement/SKILL.md`, and its section 4 for the review.
Delegate a task to one subagent, and finish a small task directly. Tasks run side by side only as the
parallel section of that skill describes, up to its cap, each subagent in its own task worktree; with
one task ready, or a harness that cannot run subagents in parallel, work one task at a time. No subagent
starts another subagent. The lead writes the spec, makes every decision, runs the status changes,
evidence, commits and verify commands (a parallel subagent runs verify and commits only in its own task
worktree, and the lead merges with `task-merge`), and makes the merge. A task that fails its check once
is done by the lead. A blocking review
finding becomes a new task file, as `../loom-implement/SKILL.md` section 4 says.

## 5. Review, close and finish

A review passes when its verdict is `pass`. Then close the item once, as
`../loom-implement/SKILL.md` section 4 describes for a pass, with its `report` and `close` commands.
Then finish it with the value of section 2: run the script's `finish <id> --no-push`, as section 5 of that
skill describes, so the run never pushes. The script rebases a moved default branch by itself, so before
a merging value check `git merge-base --is-ancestor <default> loom/<id>`; when it fails and section 9 does
not allow the rebase, stop as below. What each value does:

- `do-nothing`: leave everything uncommitted in the worktree folder. Name that folder and the uncommitted
  paths in the report.
- `commit-branch`: keep the branch and print the push command for the owner to run. Never push.
- `commit-branch-merge`: merge by fast-forward under the merge rules of `../loom-implement/SKILL.md`
  section 5 before the next row starts. Print the push command for the owner, with the commits it would
  publish.
- `commit-branch-merge-push`: merge as `commit-branch-merge` does, including its stops. The push-only
  stops of loom-implement do not apply. Then do not push: print `git push <remote> <default>` and list the
  commits that `git log <remote>/<default>..<default>` shows after the merge.

A conflict, or a moved default branch, at a merge is a hard stop (section 8), unless section 9 allows the
rebase.

## 6. questions.md

An item with a `proposed` row gets its questions file as the section `### questions.md` of
`../loom-implement/SKILL.md` says, in every finish value that commits; `finish` writes it. Full mode writes none, because it
marks no row `proposed`. The run adds nothing to that rule.

## 7. Status line

After every step, print exactly one line in this shape:

`autopilot: done <ids> | blocked <ids or none> | next <id or none> | stop <reason or none>`

`done` lists the named rows whose work item is closed after a passing review and finished under the
finish value. Under `commit-branch` and `do-nothing` the default branch never shows that: read the spec's
`status: done` on the work branch or in its worktree. `blocked` lists the rows set aside under
section 8 and the rows skipped because they depend on one of them, or `none`. `stop` names the
run-ending stop of section 8 and the row it stopped on, or `none`. `stop` is for run-ending stops only.
When `stop` is not `none`, `next` is `none`, because the run does not go on. Otherwise `next` names the
next row, or `none` when the run has no row left. The goal judge reads this line, so it is printed on
every turn, including the turn of a stop.

The run's state lives in the work item files, in `docs/ROADMAP.md` and in the branches. Auto-compaction
is accepted: after it, read the roadmap and the item folders again before the next step, then print the
status line.

## 8. Stops and set aside

Run-ending stops end the run in both modes. Report the state and start no further row:

- a serious matter, which the run never decides by itself: a step that would lose data that reverting
  commits cannot restore, spending money, using secrets or credentials, sending anything outside the
  machine, or changing files outside the repository;
- any push, pull request or remote creation. The run never does these, with or without a remote;
- a merge that is not safe under the merge rules of `../loom-implement/SKILL.md` section 5, including a
  conflict and a moved default branch, except where section 9 allows the rebase;
- uncommitted changes of the user on a path that a row owns, as recorded in section 2, step 4;
- a question that `../loom-implement/SKILL.md` asks the user and this skill does not decide.

Set aside. A blocked item does not end the run. This covers a task blocked after two failed attempts, and
a task that needs a change outside its owned paths, which the run marks blocked instead of asking. Then:

1. On the work branch `loom/<id>`, in its worktree folder, commit the task file with its status
   `blocked` and its notes under `## Notes`. Partial work may stay uncommitted there. Keep the branch and
   the worktree. Never merge the branch.
2. On the default branch, in the main checkout, add to `docs/ROADMAP.md` one line that starts with
   `Set aside:` under `## Notes`, below the `### R<n>` heading of the row. Create the heading when it is
   missing. The line names the work branch `loom/<id>` and the reason. The row's Work stays `none`,
   unless the work item folder is on the default branch.
3. Run `node .loom/validate.mjs index`. Run
   `node .loom/validate.mjs check`. Commit the roadmap and the pages alone, as `docs: set aside <id>`.
   Stage only those paths.
4. Continue only with rows that do not depend on the set-aside row. Judge the dependence from the rows'
   Items, notes, specs and owned paths. When unsure, the row depends. A dependent row is not run; it is
   listed as blocked in the status line.

A row found to depend only after its documents exist, for example when the overlap check of
`../loom-implement/SKILL.md` section 1 names a set-aside item, is set aside the same way, with the reason.
Its documents are committed on its own branch first, as section 1 of that skill does. Any other overlap
is a stop, as loom-implement says.

The `Set aside:` line of a row that waits for another names that row. While the run continues a row, the
overlap check of `../loom-implement/SKILL.md` section 1 does not count the work item of a row that waits
for it, directly or through another waiting row; otherwise the two would block each other for good. The
waiting row runs after the one it waits for.

## 9. Running again

Running autopilot again on the same rows continues each row from its stage. Read the stage from the
files on the default branch, the main checkout and the work branch `loom/<id>` with its worktree
`.loom/worktrees/<id>`:

- no work item yet: a new row, section 3;
- an interview and no spec: write the spec from the interview, section 3;
- spec `open` or `active` with open tasks: continue at section 2 of `../loom-implement/SKILL.md`;
- every task done and no review: the review of section 4 of that skill;
- review `pass` and not merged: close and finish, section 5;
- spec `done` on the default branch: done, skipped;
- under `commit-branch` or `do-nothing`, spec `done` only on the work branch or in its worktree: finished
  and waiting for the owner, skipped.

Unmerged work is found on its work branch and in its worktree; `../loom-implement/SKILL.md` section 1
resumes the worktree. Done rows are skipped.

A continued item gets its blocked task set back to `open`, for one new try. The change is committed on
the work branch. Partial work that the earlier run left uncommitted in that worktree is the run's own, so
it is not a change the run did not make, and nothing is asked about it. A claimed task that section 2 of
`../loom-implement/SKILL.md` calls possibly your own interrupted run is resumed without asking; a task
that someone else holds stays theirs.

When a continued branch is behind the default branch, rebase it in its worktree under the rebase rule of
`../loom-implement/SKILL.md` section 5, at the latest before its review. A rebase needs a clean worktree:
when the worktree is clean as the item is continued, rebase before the first open task, so that the task
sees what has merged since; otherwise rebase after the last task is committed. The `verify` commands of
that rule run only for the tasks that are `done`. After the last task and before the review, remove the
row's `Set aside:` line on that branch, run `node .loom/validate.mjs index`,
because the owner's page lists that line, commit the change with the page, and review the
item again before it merges. A `do-nothing` run commits no task, so it neither rebases nor removes the
line; its report's `Needs you` section names the line to delete after the owner merges. Without a
set-aside row or a continued branch, a moved default branch or a conflict at merge stays a hard stop, as
before.

When a continued item is set aside again, step 2 of section 8 replaces the row's earlier `Set aside:` line
instead of adding a second one, and when nothing changes, step 3 makes no commit.

## 10. Report

Finish with:

- each work item run, with its id;
- its commits in order, oldest first, from its review `base` to its tip, and its review verdict;
- the path of its `report.md`: `docs/work/<id>/report.md`, or on the work branch `loom/<id>` when the
  item is unmerged. A set-aside item has no report yet, because closing writes it: point to the notes of
  its blocked task instead;
- each set-aside row and each skipped row, with its reason, its work branch, and the command to
  continue it: `loom-autopilot <ids>`;
- every `proposed` decision of each item, so the user can check it, and the `assistant` decisions for
  information;
- the command left to the owner for the finish value used: the push command under `commit-branch` and
  `commit-branch-merge`, the push command and the commits it would publish under
  `commit-branch-merge-push`, or the worktree folder under `do-nothing`. The `Needs you` section of each
  report names the same command;
- the owner's page `docs/work/INDEX.md`, which lists the finished items and the set-aside notes.

Summarise the report in the user's language. Say that a stacked run is reverted in that commit order,
newest first. An item with a `proposed` row can be reverted with `loom-review-proposed`, and only after
the user says yes.

Never push. Never open a pull request. Never revert anything: that is `loom-review-proposed`, and only on
the user's yes.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block and
written for the harness in use. Recommend `/loom-review-proposed` first when any `proposed` row waits, and
`/loom-roadmap` when none does. Start none of them yourself.

```
/loom-review-proposed
/loom-roadmap
```
