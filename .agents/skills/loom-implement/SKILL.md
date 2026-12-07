---
name: loom-implement
description: Work a work item one task at a time, with one commit per task, then review and close it, writing the spec first when there is none. Use when the user asks to implement, continue, review or finish a work item, or to plan and build one in one run.
license: MIT
metadata:
  internal: true
---

# loom-implement

One task at a time, in this checkout. Chat in the user's language; documents are English. This skill is
for an owner who stays; an owner who leaves uses `loom-autopilot`.

Adapted from mattpocock/skills (MIT).

## 1. Open

Pick the work item the user named, or the single one that is `active` or `open`; ask when several
qualify. Being asked to work it is the approval: set an `open` spec to `status: active`, unless a
question in it is still undecided, which you ask first when it has an `interview.md`. A line in the
spec starting with `undecided:` is an undecided question. A work item without an `interview.md` stays
delegated while it is implemented: its open choices are settled under section 3, step 2, and the run
goes on unless one is a serious matter. A work item with no task files gets them first: follow
`../loom-spec/SKILL.md` sections 1 to 5, then go on here. Invoking this skill is the approval, and the
spec skill asks nothing more than the stops below allow. An order in plain words with no work item
becomes one: make the folder `docs/work/<id>/` and its `spec.md` from the template of the spec skill.

Read the finish mode now, as section 5 describes; an unknown value stops the run here, before any task
is taken.

Overlap check, before anything else is done: list the owned paths (`owns` of the task files) of this
work item's tasks that are not `done` or `dropped`. For every other work item whose spec `status` is
`active`, read its task files from the default branch and from every `loom/*` branch (for example
`git show <branch>:docs/work/<id>/tasks/<file>`), and take the owned paths of its tasks that are not
`done` or `dropped`. If any owned path of this work item equals or sits inside an owned path of another
active work item, stop and name that work item and the overlapping path.

Work on the branch `loom/<id>`, in this checkout:

- If the branch does not exist, create it from the current branch and remember that branch name.
  Otherwise switch to it. Uncommitted changes that are not yours stay where they are; when they sit on
  a path a task owns, ask first.
- Commit the documents this work item created or changed before the first task: its folder,
  `docs/ROADMAP.md`, its decision records, its research records and `GLOSSARY.md`. This commit and the
  closing one come on top of the one commit per task.

Stop to ask the user only for: an undecided question in a work item with an `interview.md` (new
evidence against a settled decision makes it one); a choice you are less than 75 percent sure of, only
in a work item with an `interview.md` (a work item without one records it as `proposed` and goes on);
a serious matter in any work item: a loss that reverting cannot restore, spending money, secrets or
credentials, sending anything outside the machine, or changing files outside the repository; a blocked
task; a claimed task that may be your own; a change outside a task's `owns`; a path in a task's `owns`
that already holds uncommitted changes you did not make; a merge that is not safe (section 5); a finish
mode that is not one of the three (section 5); an overlap with another active work item; and before
pushing or opening a pull request. Otherwise keep going until section 5.

## 2. Next task

Take the lowest-numbered `open` task whose blockers are all `done` or `dropped`. A task `claimed` by
someone else is theirs, and a claim is visible to you only once their branch is pushed, so fetch
before choosing when there is a remote. A `claimed` task that nobody else is shown to hold, claimed in
this checkout or by a commit of this user, may be your own interrupted run: show what it changed and
ask whether to resume it. On yes, continue at section 3 with that task. A `blocked` task needs its
blocker resolved first.

- Open tasks remain: go to section 3.
- Every task is `done` or `dropped` and `review.md` is missing or not `pass`: go to section 4.
- Every task is `done` or `dropped` and the review passed: go to section 5. When the spec is still
  `active`, close it first as the pass case of section 4 describes.
- Nothing can start: report what blocks what, recommend a next step, and stop.

## 3. Work it

1. Run `git status`; when a path in `owns` already holds uncommitted changes you did not make, ask. Then
   set the task `status: claimed`.
2. Implement the task, changing only the paths in `owns` and the task file. When `GLOSSARY.md` exists,
   name identifiers, tests and text with its terms. A term the work settles may always be added to that
   file, as the Glossary section of `../loom-interview/SKILL.md` says, and goes into the task's commit.
   When the work needs more, say so and ask before widening `owns`. Weigh a choice of your own as
   section 1 of `../loom-spec/SKILL.md` does: at least 75 percent sure, record it as a row with the
   source `assistant` in the spec's decision table; less sure, and the work item has an `interview.md`,
   ask it in a plain chat round numbered `S1`, `S2` and wait. Less sure, and there is no
   `interview.md`: record it as a row with a source starting with `proposed` in the same table, and go
   on, unless it is a serious matter of section 1, which stops the run. Editing that table is always
   allowed. A change outside every task, such as a documentation pass, is not part of this run: ask
   whether to make it a task, or record it under `## Notes` of the work item.
3. Run the checks that the repository's instruction file names for the paths you changed, the narrowest
   that covers them. When the file names none, say so in the task's notes. Say in the task what you
   ran and what it showed; a check that fails is fixed, not skipped.
4. Tick the acceptance items that hold, set `status: done`, and commit the change and the task file as
   one commit. In a `do-nothing` run make no commit: leave both uncommitted in the checkout and go on.
5. After two failed attempts, set `status: blocked`, write what failed under `## Notes`, recommend a
   next step, and stop.

Return to section 2.

## 4. Review

Run loom-review in a sub-agent. Give it the work item id, say that loom-implement is calling it, and
name the finish mode of this run. The sub-agent must be able to change files, because loom-review fixes
what it finds: pick it by the order under Agents, and pass over a profile that may not change files.

Decide the depth by the rule of `../loom-review/SKILL.md` section 2, from the number of tasks and the
changed paths. For a deep review, start its two read-only readers (Standards with the smell baseline,
and Spec) in one message, tell each to change nothing, give each the base commit, and give the
sub-agent above both lists as the writer. Say the depth in the sub-agent's prompt.

loom-review reviews the diff from the branch point against the spec (every acceptance item) and against
the repository's written rules. It commits each of its fixes, writes `review.md` of this work item in
the shape of `templates/review.md` beside this file, and reports the verdict. It leaves the review file and the spec ticks uncommitted for you. Then act on the
verdict:

- `pass`: Close the item:
  1. Write `docs/work/<id>/report.md` from `templates/report.md` beside this file, in plain words for an
     owner who does not read the code. The Checked list copies the review's labels.
  2. When the spec holds a decision row with a source starting with `proposed`, write
     `docs/work/<id>/questions.md`: one line for each such row with its decision, and the line
     `Commits:` followed by the commits of this work item from `git log`.
  3. Set the spec `status: done`, and when `docs/ROADMAP.md` has a row for this work item set the row's
     Work and Status by hand.
  4. Delete the interview, the task files and the review file. Git history keeps them.
  5. Commit all of it as `docs: close <id>` (in a `do-nothing` run, leave it uncommitted).
  Then go to section 5.
- A blocking finding remains after loom-review's fix rounds: write it as a new task file in the same
  shape as the others, with the next number, and name that task as the finding's resolution in the
  review file, which records `changes-required`. Commit the review file, the spec ticks and the task
  file as one commit, and return to section 2.

In a `do-nothing` run neither case commits anything.

## 5. Hand over

Report the tasks closed, the review verdict, the finish mode and its outcome, and the report: give its
path, `docs/work/<id>/report.md`, and summarise it in chat in the user's language. List every decision
with the source `assistant`, and every decision with a source starting with `proposed`, for
information. When `proposed` rows exist, `loom-review-proposed <id>` may be one of the alternatives in
Next step. A caller that runs without the user, such as `loom-autopilot`, replaces the asking and these
lists with its own rules.

The finish mode is the line `Finish mode:` in the loom block of the instruction file (`AGENTS.md`). A
missing line means `commit-branch`. The user's words in this run may choose another of the three, for
this run only. The three modes are `do-nothing`, `commit-branch` and `commit-branch-merge`. Any other
value, including the retired `commit-branch-merge-push`, stops the run and asks: name the value, and
tell the user to choose one of the three. Do not guess a mode.

- `do-nothing`: leaves the finished code, the review fixes and the report uncommitted on the branch,
  and merges, deletes and pushes nothing. The report names every uncommitted path and says that this
  run is the exception to one commit per task.
- `commit-branch`: commits whatever is left, switches the checkout back to the branch it was on and
  keeps the work branch. With a git remote, ask before pushing the branch and opening a pull request;
  the GitHub CLI is optional, and without it print the push command. A person merges.
- `commit-branch-merge`: merges without asking, by fast-forward only, and never pushes. Stop and ask
  when the working tree is not clean, when a commit has an author email other than the configured one,
  when the fetch fails or the default branch is behind its remote, when the work branch is checked out
  in another worktree, or when the work branch changed a path outside the work item folder, the roadmap
  and the paths its tasks own. With no git remote, skip the fetch and the behind-the-remote checks. The
  default branch is the one the remote's HEAD names, otherwise the only local `main` or `master`; ask
  when it is neither or both. When the default branch
  has moved, rebase the work branch onto it; stop and ask on any conflict that is not plain text in a
  document, and rerun the checks of section 3 after a rebase. Then switch to the default branch, run
  `git merge --ff-only loom/<id>`, delete the work branch with `git branch -d`, and print the push
  command and the commits it would publish.

## Agents

Section 3 may be delegated, and section 4 is. Pick each sub-agent in this order:

1. An agent profile or role that the user or the repository has configured in the harness and that
   fits the work. This is the configured profile order; `loom-implementer` and `loom-reviewer` are
   examples, not requirements.
2. Otherwise a general sub-agent, with its role stated in the prompt.

Do a task small enough to finish directly without a sub-agent. Status changes and commits stay with
you; the exception is the fix commits that loom-review makes inside section 4. A sub-agent changes
only the paths in `owns` and starts no further sub-agent. Check its result by reading what it changed
and what it says it ran.

Hand the sub-agent the approach with the task, as `../loom-spec/SKILL.md` section 3 asks of its
author: a sub-agent that has to design spends most of its output on reasoning. A profile with a lower
effort setting suits such a task, and the owner sets it.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

After closing, recommend what remains: `loom-roadmap` when `docs/ROADMAP.md` has items left, otherwise
`loom-interview` for the next piece of work. After a stop that waits for a decision only the user can
make, name that decision as the question instead of a command: a command that continues would stop at
the same point. Recommend the continuing command, such as `loom-implement <id>`, only when it can
proceed without that decision.
