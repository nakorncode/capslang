---
name: loom-implement
description: Work a work item one task at a time, with evidence and one commit per task, then review and close it, writing the spec first when there is none. Use when the user asks to implement, continue, review or finish a work item, or to plan and build one in one run.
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
goes on unless one is a serious matter. A work item with no
task files gets them first: follow `../loom-spec/SKILL.md` sections 1 to 5 for its interview, the order or
the conversation, and then go on with the rest of this section, the overlap check and the worktree included. Invoking this skill is the approval, and the spec skill
asks nothing more than the stops below allow. An order in plain words with no work item becomes one
with `node <script> create item <slug>`.
When `docs/ROADMAP.md` exists, run `node .loom/validate.mjs roadmap` first. Run
`node .loom/validate.mjs check`. Read the `finish` value in `.loom/config.json` now, as section 5 describes;
an unknown value stops the run here, before any task is taken.

Overlap check, before anything else is done: list the owned paths (`owns` of the task files) of this
work item's tasks that are not `done` or `dropped`. For every other work item whose spec `status` is
`active`, read its task files from the default branch and from every `loom/*` branch (for example
`git show <branch>:docs/work/<id>/tasks/<file>`), and take the owned paths of its tasks that are not
`done` or `dropped`. If any owned path of this work item equals or sits inside an owned path of another
active work item, stop and name that work item and the overlapping path. Do not wait and do not
schedule a later run.

Work on the branch `loom/<id>` in a git worktree of its own:
- In the main checkout: if `loom/<id>` does not exist, create it from the current branch. Then, on
  `loom/<id>`, commit first the uncommitted documents this work item created or changed: its folder,
  `docs/ROADMAP.md`, its decision records, `docs/decisions/INDEX.md`, its research records and `GLOSSARY.md`;
  this commit and the closing one come on top of the one commit per task. Then switch the main checkout
  back to the branch it was on before. Leave other uncommitted changes out of your commits.
- If a worktree folder `.loom/worktrees/<id>` already exists, resume it and check that it is on
  `loom/<id>`. Otherwise add it with `git worktree add .loom/worktrees/<id> loom/<id>`.
- Every later command, every status change and every commit of this run happens inside that worktree
  folder, except the questions file commit of the merging finish values, which section 5 makes in the
  main checkout. Leave other uncommitted changes of the main checkout alone.
- Keep the session's own working directory in the main checkout. Reach the worktree by naming it in the
  command, as in `git -C .loom/worktrees/<id> status`, or by changing into it for that one command only,
  as in a subshell. A session that has moved into the folder holds it open, and on Windows section 5
  then cannot remove it. Read and edit files by their path under `.loom/worktrees/<id>`, and give that
  folder to every sub-agent.

Stop to ask the user only for: an undecided question in a work item with an `interview.md` (new
evidence against a settled decision makes it one); a choice you are less than 75 percent sure of, only
in a work item with an `interview.md` (a work item without one records it as `proposed` and goes on);
a serious matter in any work item: a loss that reverting cannot restore, spending money, secrets or
credentials, sending anything outside the machine, or changing files outside the repository; a blocked
task, a claimed task that may be your own,
a change outside a task's `owns` (including another uncommitted change a
task needs), a path in a task's `owns` that already holds uncommitted changes you did not make,
uncommitted changes at closing beyond the review record, outside a `do-nothing` run (step 4), a merge
that is not safe (step 5), a conflict beyond the rule of `commit-branch-merge` (step 5), a finish value
that is not one of the four (step 5), an overlap with another active work item (naming it), a stale lock
file that a merge finds (naming it), a worktree that is not clean when it must be removed, and before
pushing or opening a pull request, except the push that `commit-branch-merge-push` makes by its own rule.
Otherwise keep going until step 5.

## 2. Next task

Take the lowest-numbered `open` task whose blockers are all `done` or `dropped`. A task `claimed` by
someone else is theirs, and a claim is visible to you only once their branch is pushed, so fetch
before choosing when there is a remote.
A `claimed` task that nobody else is shown to hold, claimed in this checkout or by a commit of this
user, may be your own interrupted run: show what it changed and ask whether to resume it. On yes,
continue at step 3 with that task. A `blocked` task needs its blocker resolved first.

- Open tasks remain: go to step 3.
- Every task is `done` or `dropped` and `review.md` is missing or not `pass`: go to step 4.
- Every task is `done` or `dropped` and the review passed: go to step 5. When the spec is still `active`
  then, because loom-review ran on its own, first close it as the pass case of step 4 does, with its
  report, evidence, owner page and closing commit.
- Nothing can start: report what blocks what, recommend a next step, and stop.

## 3. Work it

Every command in the steps below runs in the worktree folder, reached as section 1 describes.

1. Run `git status` first; when a path in `owns` already holds uncommitted changes you did not make,
   ask; then set `status: claimed`.
2. Implement the task, changing only the paths in `owns` and the task file. When `GLOSSARY.md` exists,
   name identifiers, tests and text with its terms. A term the work settles may always be added to that
   file, as the Glossary section of `../loom-interview/SKILL.md` says, and goes into the task's commit.
   When the work needs more, say so and ask before widening `owns`. Weigh a choice of your own as
   section 1 of `../loom-spec/SKILL.md` does: at least 75 percent sure, record it as a row with the
   source `assistant` in the spec's decision table; less sure, and the work item has an `interview.md`, ask it
   in a plain chat round numbered `S1`, `S2` and wait. Less sure, and there is no `interview.md`:
   record it as a row with a source starting with `proposed` in the same table, and go on, unless it
   is a serious matter of section 1, which stops the run. Editing that table is always allowed. A change outside
   every task, such as a documentation pass, is not part of this run: ask whether to make it a task,
   or record it under `## Notes` of the work item before anything is committed.
3. Run the verify command with the action script `scripts/loom.mjs` beside this file, from the worktree
   folder: `node <script> verify <id> <NN>`; a sub-agent that did the task has already run it (see
   Agents). For `verify: none` the script runs nothing, writes a plain note under Evidence and sets the
   task done; the review's full check proves it. When the task has `test_first: true`, first run
   `node <script> verify <id> <NN> --red` before the change, which records a failing run and refuses a
   passing one; the green run is refused until that red run is in the task's evidence.
4. On exit 0 the script has written the evidence block (the line `$ <verify command>`, the output as
   printed, and the line `exit 0`) and set `status: done`; never type or edit that block by hand. Tick
   the acceptance items. When the script reports a failure it has written nothing.
5. Run `node .loom/validate.mjs check`, then commit the change and the task file as one commit. In a
   `do-nothing` run make no commit: leave both uncommitted in the worktree folder and go on.
6. After two failed attempts, set `status: blocked`, write what failed under `## Notes`,
   recommend a next step, and stop.

Return to step 2.

### Parallel tasks

When `node <script> ready <id>`, run in the worktree folder, names more than one task, they may run side
by side. It prints the tasks that are open, unblocked and own paths that do not overlap each other or a
task already running, up to the cap: the `parallel` key of `.loom/config.json`, 3 when it is absent, where
1 turns the parallel build off. A harness that cannot run sub-agents in parallel works one task at a time
and says so in the report.

1. `node <script> task-start <id> <NN>` makes the branch `loom-task/<id>/<NN>` and its own worktree
   `.loom/worktrees/<id>--<NN>`, sets the task `claimed` there, and prints the folder.
2. A sub-agent works only in that folder: it implements the task, runs `verify` with the script from
   there, ticks the acceptance items and commits once. It never touches the work item's worktree.
3. The lead merges the finished tasks one at a time with `node <script> task-merge <id> <NN>`, run in
   the work item's worktree folder. It rebases the task onto the work branch, runs `verify` again and
   fast-forwards. Exit 2 (a conflict) or 3 (the rerun failed) merges nothing: run
   `node <script> task-drop <id> <NN>`, then redo that task once, one at a time, on the new tip; a
   second failure blocks it (step 6 above).
4. Return to section 2.

## 4. Review

Before the review, run `node <script> checks <id>` in the worktree folder. When `.loom/config.json` sets
`typecheck` or `suite`, it runs each and writes `evidence/typecheck.md` and `evidence/suite.md`; a
failure is a blocking finding and becomes a new task, as below. After the last parallel task is
merged, run it again. The review runs the repository's own full check once, as its rules name it, and a
failure there is a blocking finding; it is the proof of every task whose `verify` is `none`.

Run loom-review in a sub-agent. Give it the work item id, say that loom-implement is calling it, and name
the finish value of this run. The sub-agent must be able to change files, because loom-review fixes what
it finds: pick it by the order under Agents, and pass over a profile that may not change files.

Decide the depth by the rule of `../loom-review/SKILL.md` section 2, from the number of tasks and the
changed paths; it counts the tasks that change code or tests. For a deep review, start its two read-only readers (Standards with the smell baseline, and
Spec) in one message, tell each to change nothing, give each the base commit and the worktree folder (so a run that left work uncommitted is read from the right diff), and give the sub-agent above both lists as the writer.
Say the depth in the sub-agent's prompt.

loom-review reviews the diff from the branch point against the spec (every acceptance item, checked by
running or reading, and ticked when it holds) and against the repository's written rules. It commits each
of its fixes, writes the review file `review.md` of this work item with the fields `work_item`, `created`,
`base` and `verdict`, in the shape of `templates/review.md` beside this file, and reports the verdict. It
leaves the review file and the spec ticks uncommitted for you. When `docs/ROADMAP.md` exists, run
`node .loom/validate.mjs roadmap` first. Then act on the verdict:

- `pass`: Close the item in this order, in every run:
  1. Run `node <script> report <id>`. It writes `docs/work/<id>/report.md` from `templates/report.md`
     with the Proof rows copied from the review, and a line starting `TODO:` in each place that needs
     prose. Replace every such line with plain words for an owner who does not read the code. `Needs you`
     names every `person` row and each command the owner must run, such as the push and the pull request
     of `commit-branch`, the push command of `commit-branch-merge`, or the commit of `do-nothing`.
     `Lessons` holds two lines: what slowed the work and what should change, or None.
  2. Add any further evidence file that the report cites, under `docs/work/<id>/evidence/`, with the
     1 MB limit and the no-secrets rule of loom-review.
  3. Run `node <script> close <id>`. It sets the spec `status: done`, refreshes the roadmap and the owner
     page, runs the check, commits the review record as `docs: close <id>`, trims the item and commits
     that as `docs: trim <id>`. The item keeps its spec, report, evidence and questions file; git history
     keeps the interview, task files and review. It refuses, naming the reason, when a `TODO:` line
     remains, a task is not `done` or `dropped`, or the worktree holds a change beyond the review record:
     the review file, the spec, the roadmap, the evidence files, the report and the two index pages.
     Stop and ask before widening that record: closing would leave out work that the review read. In a
     `do-nothing` run use `close <id> --no-commit`, which stops after the check; the owner commits and
     then runs `node <script> trim <id>`.
  Then go to section 5.
- A blocking finding remains after loom-review's fix rounds: write it as a new task file in the same
  shape as the others, with the next number, and name that task as the finding's resolution in the review
  file, which records `changes-required`. Commit the review file, the spec ticks, the task file and any
  evidence files as one commit, and return to step 2.

In a `do-nothing` run neither case commits anything (section 5).

## 5. Hand over

Report the tasks closed, the review verdict, the finish mode and its outcome, and the report: give its
path, `docs/work/<id>/report.md`, and summarise it in chat in the user's language. List every decision
with the source `assistant`, and every decision with a source starting with `proposed`, for
information. When `proposed` rows exist, `loom-review-proposed <id>` may be one of the alternatives in
Next step. A caller that runs without the user, such as `loom-autopilot`, replaces the asking and these
lists with its own rules.

The `finish` value in `.loom/config.json` says how a work item whose review verdict is `pass` ends.
Read it from the file: a missing file or a missing `finish` key means `commit-branch`. The user's words
in this run may choose another of the four, for this run only. The four values are `do-nothing`,
`commit-branch`, `commit-branch-merge` and `commit-branch-merge-push`. Any other value, including the
retired `branch` and `merge`, stops the run and asks: name the value, and tell the user to run
loom-init, which converts a saved `branch` or `merge` once. Do not guess a mode.

Run `node <script> finish <id>` from the main checkout, never from inside the worktree folder, with
`--mode <value>` when this run chose another value, and `--no-push` unless the user asked for the push of
`commit-branch-merge-push`. It exits 0 when done, 1 on a refusal with nothing changed, and 2 when it stops
for you: quote its reason and ask. What each value does:

- `do-nothing`: leaves the finished code, the review fixes, the report, its evidence and the owner page
  uncommitted in the worktree folder; merges, deletes and pushes nothing, and keeps the branch and the
  worktree. The report names the worktree folder and every uncommitted path, and states that this run is
  the exception to one commit per task.
- `commit-branch`: commits the questions file on the work branch, removes the worktree and keeps the
  branch. With a git remote, ask before pushing the branch and opening a pull request; the GitHub CLI
  is optional, and without it print the push command. A person merges.
- `commit-branch-merge`: merges without asking, by fast-forward only. It stops, exit 2, when the fetch
  fails or the default branch is behind its remote; the worktree is not clean; the work branch holds,
  after the closing commit, a change outside `docs/work/<id>/`, the two index pages and the roadmap; a
  commit has an author email other than the configured one; or `.loom/merge.lock` exists, which only the
  owner removes after checking that no merge is running. When the default branch has moved it rebases
  the work branch, resolving only the two generated index pages by regenerating them, and aborts and
  stops on any other conflict; after a rebase it reruns the check and each task's `verify`, read from
  the closing commit. Then it fast-forwards, commits the questions file, removes the worktree and
  deletes the branch. It never makes a merge commit and never pushes: print the push command and the
  commits it would publish. After a stop, the ways on are to leave the branch, or to bring it up to date
  as the user asks and review again (section 4). Once the merge has run, the default branch holds the
  work; if the worktree removal then stops, clean the folder, remove it with a plain `git worktree
  remove` and run `git branch -d` on the work branch.
- `commit-branch-merge-push`: as `commit-branch-merge`, and before any merge it also stops when there is
  no remote or the default branch holds a commit the remote lacks, which it lists. After the merge it
  pushes the default branch, unless `--no-push` is given.

A closed work item whose spec holds decision rows with a source starting with `proposed` gets
`docs/work/<id>/questions.md` in every finish value that commits; `finish` writes and commits it.
`loom-review-proposed` reads it, and its `Commits:` line lists the work item's commits for a revert. The
`do-nothing` value writes none.

## Agents

Step 3 may be delegated, and step 4 is. Pick each sub-agent in this order:

1. An agent profile or role that the user or the repository has configured in the harness and that
   fits the work. This is the configured profile order; `loom-implementer` and `loom-reviewer` are
   examples, not requirements.
2. Otherwise a general sub-agent, with its role stated in the prompt.

Do a task small enough to finish directly without a sub-agent. Status changes, evidence and commits
stay with you; the exceptions are the fix commits that loom-review makes inside step 4, and a parallel
task, whose sub-agent runs `verify` with the script and commits in its own task worktree. You check a
sub-agent's result by reading its evidence block, as below, and `task-merge` runs `verify` again. A
sub-agent starts no further sub-agent.

Hand the sub-agent the approach with the task, as `../loom-spec/SKILL.md` section 3 asks of its author: a sub-agent that has to design spends most of its output on reasoning. A profile with a lower effort setting suits such a task, and the owner sets it.

A sub-agent that implements a task proves it once, at the end, with `node <script> verify <id> <NN>` from
the worktree folder: the script writes the evidence block and the status. While it works it runs one test
file at a time and sends the output of every run to a file, then reads the totals from that file, so
that no run is repeated to see them. When it returns, read the evidence block: one that ends in `exit 0`
is the proof, and you do not run the command again; when the block is missing or ends otherwise, run
`verify` yourself. The review's full check and the `verify` rerun of `task-merge` cover what a single
task run does not.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

After closing, recommend what remains: `loom-roadmap` when `docs/ROADMAP.md` has items left, otherwise
`loom-interview` for the next piece of work. After a stop that waits for a decision only the user can
make, name that decision as the question instead of a command: a command that continues would stop at
the same point. Recommend the continuing command, such as `loom-implement <id>`, only when it can
proceed without that decision.
