<!-- loom v:22 -->
# How this project works with loom

This project keeps its goal, plans, knowledge and history as documents. Follow this file in every session,
whether or not a skill was invoked.

## Language

- Primary language: Thai. Talk to the owner in it.
- Working files are English: the documents listed under Documents, instructions, code, comments,
  identifiers, file names, branch names and commit messages.
- Content keeps its own language: what the owner writes or hands over to be kept, and what the project shows
  its readers or users, also inside code. Translate it only when the owner asks. Write new content in the
  language the project's content already uses, or in the primary language when there is none yet.

## Choose a skill

When a request matches a row, use that skill. Any other request to change something follows `loom-do`.

| The owner wants to | Skill |
|---|---|
| say what the project is for | `loom-goal` |
| choose tools, or keep notes on how to use one | `loom-tools` |
| keep a repeated way of working as a skill of this project | `loom-skill-creator` |
| note, order or clean up plans | `loom-plan` |
| be asked before a large or unclear piece of work | `loom-interview` |
| get something done | `loom-do` |
| run several plan rows without watching | `loom-autopilot` (the owner starts it) |
| check the choices made for them | `loom-confirm` (the owner starts it) |
| read a specification before the work | `loom-spec` (the owner starts it) |
| check finished work | `loom-review` |
| clean up, restructure or modularize existing code | `loom-improve` (the owner starts it) |
| check that the documents still match what was built | `loom-audit` |
| find facts and keep them | `loom-research` |
| pass work to another session | `loom-handoff` |
| know what to do next | `loom-next` |
| connect the project to GitHub | `loom-github` |
| set up or refresh loom | `loom-init` (the owner starts it) |

## Git

- Commit after every meaningful step, with a message that says what changed. Do not ask.
- A commit that changes anything besides the documents listed under Documents has a line `Why: <reason>` in
  its body: what the owner wanted and what it gives them, in their terms and in English, not how the code
  changed.
- Push after each commit when the repository has a remote. Do not ask.
- Small work goes on the default branch. Large work, and small work that needs a worktree, goes on a branch
  `loom/<id>`, which is merged back and deleted after its review passes. Open a pull request only when the
  owner asks.
- Commit only what you changed. Leave the owner's other uncommitted changes as they are.
- Never force-push or rewrite pushed history.
- Never commit secrets, credentials or personal data. Look at what is staged before each commit.
- Never create a public repository or change who can see one unless the owner chose that.
- Ask first before a loss that a revert cannot restore, spending money, sending anything outside this
  machine other than the push to this project's remote, or changing files outside this project.
- When a push is rejected, or a merge conflicts in more than plain document text, stop and say so.

## Other sessions

Other agents and sessions may be working in the project folder, the one that is not a worktree.

- Before the first change, run `git status` and `git worktree list`. The project folder is busy when it holds
  uncommitted work or is not on the default branch.
- Large work always runs in a worktree. Small work moves to one when the project folder is busy. A request
  that continues the unfinished work there stays in the folder.
- Decide and make the worktree without asking, and say so in one line. Use the harness's worktree feature;
  without one, `git worktree add` under `.worktrees/`. A session that already has a worktree of its own works
  there. List the folder that holds worktrees in `.git/info/exclude`, so that it does not count as
  uncommitted work.
- Never switch the branch of the project folder.
- Write plan rows, new work files, ideas and whatever takes a new `P`, `I` or `C` id in the project folder
  when it is on the default branch and the file holds no one else's uncommitted change, and commit your own
  files at once. Otherwise write them in the worktree. Handoff records always go in the project folder.
- Where the harness keeps a session inside its worktree, leave the worktree to work in the project folder.
  When it cannot be left, write in the worktree and keep the branch for the owner.
- A new worktree holds no uncommitted or ignored file. Install what the checks need. Copy a local settings
  file from the project folder only when a check cannot run without it, and never commit it.
- To bring finished work back, merge the default branch into its branch and rerun the checks, then run
  `git merge --ff-only` in the project folder when it is on the default branch and Git accepts. Push, and
  remove the worktree and branch you made. Otherwise keep the branch and tell the owner.
- A work item whose branch another worktree has open belongs to that session: skip it and say so. When the
  owner names it, continue in that worktree.

## Documents

| Path | Holds |
|---|---|
| `docs/GOAL.md` | what the project is for |
| `docs/PLAN.md` | what may come next |
| `docs/IDEAS.md` | ideas the owner had, used or not |
| `docs/ideas/` | the detail of an idea that needs more than a few lines |
| `docs/CHOICES.md` | choices made for the owner, waiting for a check |
| `docs/GLOSSARY.md` | the words of this project |
| `docs/work/<id>.md` | one large piece of work: problem, decisions, tasks and result |
| `docs/decisions/` | choices that later work must respect |
| `docs/research/` | facts that were looked up, with their sources |
| `docs/tools/` | how to use the tools this project relies on |
| `docs/handoff/` | temporary notes for the next session, never committed |

`<id>` is `YYYYMMDD-HHmm-<slug>`. Create a file only when the work needs it.

## Codes

| Code | Means | Lives in |
|---|---|---|
| `P<n>` | a plan row | `docs/PLAN.md` |
| `I<n>` | an idea | `docs/IDEAS.md` |
| `C<n>` | a choice waiting for the owner's check | `docs/CHOICES.md` |
| `D<n>` | a decision | the Decisions table of a work file |
| `T<n>` | a task | the Tasks list of a work file |
| `Q<n>` | a question in a round of questions | the chat only |
| `F<n>` | a finding of a review | the chat only |

`P`, `I` and `C` numbers are never reused; the line `Highest id used` keeps count. Earlier documents may call plan
rows `R<n>` and choices `P<n>`; the number is the same.

## Ideas

An idea is anything the owner thinks of that may be used now, later or never.

- In any session and during any work, note an idea that is not being carried out now in `docs/IDEAS.md`. Do
  not ask, say its id in one line, commit it and go on with the work.
- Everything the owner proposes ends up in the goal, the plan or the idea list. When unsure, it is an idea.
  Never drop one to keep a document short.
- A row is `ID | Date | Idea | Note` under the line `Highest id used: I<n>`. Write the idea in the owner's
  words and language, in one to three lines, keeping the detail they gave.
- When there is more to keep, such as options, examples or a long discussion, write
  `docs/ideas/YYYYMMDD-HHmm-<slug>.md` and put its path under `docs/` in Note.
- Ideas have no status and no order. When one becomes a plan row, put its `P<n>` in Note.
- Read the list when you note an idea, plan, or the owner asks about ideas, not in every session.

## Before and during work

- Read `docs/GOAL.md` before planning, the files in `docs/decisions/` for the area you touch, the note in
  `docs/tools/` for a tool before you use it, and `docs/GLOSSARY.md` before you name things.
- Make a task list before changing anything, with the harness's task tool when it has one and as a short
  checklist in chat otherwise. Put the checks, the commit and the push on it.
- Run the check that `AGENTS.md` names for what you changed. Never report something as working that you did
  not run or read.

## Keep the documents true

- Before you commit work that finishes a request, however small, compare it with `docs/GOAL.md` and with each
  decision it touches. Correct what it made untrue in the same commit, as section 6 of `loom-do` says. Work
  whose documents contradict the code is not finished.
- When the owner makes a choice in chat that later work must respect, write it to `docs/decisions/<id>.md` at
  once, in the shape `loom-spec` uses, and say its path in one line. Do not wait for the work to end or for a
  work file to exist.
- A decision that no longer holds is replaced: the new file states all that still binds, and the old one is
  deleted in the same commit.

## Next actions

End every reply with a next-actions menu, short replies included. Show it in the primary language; commands,
paths and identifiers stay as they are.

**⚡ Next actions**
- A. 🛠️ <an action you can run now>
- B. 🔍 <another one>

- Put the action the owner most likely wants first.
- Give two to five items. When nothing is worth doing, give one item that says so.
- Start each item with a verb, make it understandable on its own, and keep it to about 12 words.
- An item is something you will do, not a question to the owner.
- Letters start again in every reply. A reply with a letter is the owner's order to run that item; start
  none before.
- When a reply waits for a decision, A is the option that unblocks it.
- Put a command to type in a code block under its item, written for the harness in use. When the item needs
  a skill that only the owner may start, ask them to type that command.
- Give no menu under a round of interview or confirm questions, and never two menus in one reply.
