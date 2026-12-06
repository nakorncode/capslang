---
name: loom-review
description: Review a branch, a diff or a work item against the repository's standards and the work item's spec, fix the findings that fall within the spec, and record the result. Use when the user asks to review a branch or diff, to check a work item before it is merged, or to run the review step on its own.
license: MIT
metadata:
  internal: true
---

# loom-review

Review one branch, diff or work item, either on its own or from loom-implement's review step. Chat in the user's language; every file, commit message and review record is English.

Adapted from mattpocock/skills (MIT).

## 1. Input

Take one of these inputs:

- A branch or a diff named by the owner. The base is the merge base of the reviewed head with the default branch, unless the owner names another commit; that commit is the base.
- A work item id. The head is the branch `loom/<id>`, and every read, check, fix and commit of the run happens in its worktree folder `.loom/worktrees/<id>`, reached as section 1 of `../loom-implement/SKILL.md` describes, with the session's own working directory outside it. When that folder is missing and the branch exists, add it with `git worktree add .loom/worktrees/<id> loom/<id>`; at the end of a direct run, remove a folder this run added with a plain `git worktree remove`, never forced. When Git refuses to add the folder because another checkout already holds the branch, the run works in that checkout instead and says so. When the branch no longer exists, report in chat only, and ask before writing or committing anything. The base is the merge base with the default branch.
- Nothing named. Review the current branch against its merge base.

The default branch is the one the remote's head names, otherwise the local `main` or `master`. Ask when neither or both exist.

Run `node .loom/validate.mjs check` before the review. A failure stops the run and is reported with its output.

When the input is a work item id, read its spec, the rows of its decision table and its task files. When the owner named a change instead of a work item, that change is the spec.

## 2. Depth and passes

Choose the depth first. A review is deep when more than one task of the work item changes code or tests, or when the diff touches auth, data handling, migrations or payments; otherwise it is light. A task that owns only Markdown, other documents or generated copies of skill text does not count. A diff with no work item has no tasks, so only the risk words decide. The review records the depth and its reason (section 5).

- Light: one pass that covers both headings below. A direct run makes it itself. When loom-implement calls this skill, it has already started a sub-agent for the run: make the same pass there, start no other sub-agent, and return the report.
- Deep: two readers run side by side, one for Standards with the baseline and one for Spec. A reader is read-only: it returns numbered findings, and the Spec reader also the proof label of each acceptance item; it writes, fixes and commits nothing. One writer then merges their lists. It checks each finding by reading the cited place, drops one it cannot confirm, adds its own, and goes on at section 3. No sub-agent starts another, so the caller starts all of them: loom-implement starts the two readers in one message and then the writer, which is given both lists and makes no second pass over what a reader covered: it confirms the lists by reading the cited places, and itself covers only what no reader covered, such as the changelog entry; a direct run starts the readers itself and is the writer.

Read the diff from the base to the head, and read whole files where a finding needs more context.

In a `do-nothing` run of a work item the finished work is not committed. The same holds for a direct run of a work item whose checkout holds uncommitted work when the run begins, as `git status --porcelain` shows. In both cases read `git diff <base>` in that folder, which covers committed and uncommitted changes, and read every untracked file that `git status --porcelain --untracked-files=all` lists.

Such a direct run commits nothing, whatever the saved finish value, because a finish mode chosen in words for an earlier run is saved nowhere. It treats its fixes and its record as a `do-nothing` run does, and the report says why nothing was committed. When it passes and the finish value is not `do-nothing`, the report names every uncommitted path and tells the owner to commit them first, because loom-implement does not close an item over uncommitted work.

### Standards

Check the diff against the repository's written rules: the instruction files at the root (such as AGENTS.md and CLAUDE.md) and any file they name, and `GLOSSARY.md` when it exists. Derive every rule from those files, and do not apply rules remembered from other repositories. Record the file that states each rule a finding breaks. A name or text in the diff that uses a term against its meaning in `GLOSSARY.md`, or gives a second word to a term the file already names, is a `minor` finding.

Then read the diff against the smell baseline in `references/smells.md`, beside this file. A smell finding is `minor`, unless it also breaks a written rule.

### Spec

Check the diff against the work item's spec: each acceptance item, checked by running its check or by reading the code, and each decision in force. Tick an acceptance item in the spec only when it holds. When the owner named a change, each claim the owner made about that change is an acceptance item.

Give each acceptance item one proof label:

- `ran`: proven by running it in this review, or shown by the `## Evidence` block of a done task of this work item.
- `read`: checked by reading only.
- `person`: still needs a person to check it.

Run the product wherever it can be run: the command, the server, or the page in a browser where the harness has one. Never label an item `ran` that was not run. A `person` item stays unticked, is not reported as proven, and does not by itself block the verdict.

For a `ran` item that no done task's evidence shows, save what the run showed as a file in `docs/work/<id>/evidence/`. Any file type serves, at most 1 MB each. Evidence never holds secrets, credentials, account data or personal data: redact it, or do not save it. Then the item is not `ran` unless a task's evidence shows it.

### Findings

Give each finding a number (F1, F2 and so on), say what is wrong and where, and name its axis (Standards or Spec). Mark its severity as `blocking` or `minor`. Mark it as within the spec when it breaks an acceptance item, a decision in force, or a rule on a path that a task of the work item owns. Any other finding is beyond the spec.

## 3. Fix rounds

- Fix every finding within the spec, in at most two fix rounds. A round fixes the open in-spec findings and then checks them. Findings still open after the second round stay open.
- Check each fix with the verify command of the task it touches, and with `node .loom/validate.mjs check`. A fix that fails either check is undone, and its finding stays open. Undo only the edits of that fix; never restore a whole file with Git, which would drop uncommitted work.
- A fix that passes its checks is one commit on the reviewed branch, with an English message that names the finding. Commit only on that branch: when no checkout is on it, do not switch and do not commit elsewhere, but report the findings and ask where to fix them. A fix that needs a path no task owns is beyond the spec.
- When the input is an uncommitted diff, no fix is committed; the report says so.
- When a work item is in the run, take the finish value that the caller names, otherwise read the `finish` value in `.loom/config.json`. A missing file or key means `commit-branch`. When the value is `do-nothing`, every fix and the review file stay uncommitted in the worktree folder `.loom/worktrees/<id>`, and the report names that folder and every uncommitted path. When the value is not one of the four known values, stop before any commit and ask.
- A change beyond the spec is never applied. Write it as a proposal with its finding number and the reason it lies beyond the spec.

## 4. Verdict

- Before the verdict, run the repository's full check once, as its rules name it. A failure is a blocking in-spec finding. It is also the only proof of a task whose `verify` is `none`.
- `pass` when no blocking in-spec finding remains after the fix rounds.
- `changes-required` otherwise.

Minor findings and proposals do not change the verdict.

## 5. Record

With a work item id, write `docs/work/<id>/review.md` with this frontmatter:

- `work_item`: the work item id.
- `created`: the time of this review, in ISO 8601 with its offset.
- `base`: the commit the reviewed diff starts from.
- `verdict`: `pass` or `changes-required`.

The body has `# Review: <work item title>`, then `## Checked` with a Depth line (`light` or `deep` and the reason), a Spec line and a Standards line, then `## Proof` with the table `Acceptance | Proof | Evidence`, one row per acceptance item: Proof holds the label, and Evidence names `evidence/<file>` or `task NN` for a `ran` row, or says how a `read` or `person` row was checked or what a person must do. The check enforces this shape for a `ran` row. Then `## Findings` as a table with the columns `#`, `Finding`, `Severity` and `Resolution`. A resolution is `fixed in commit <hash>`, `fixed, uncommitted`, `fix task NN`, `proposal`, `open` or `accepted debt`. Last comes `## Accepted debt`, listing each item left on purpose and its reason, or `none`.

Then run `node .loom/validate.mjs check`. In a direct run, commit the review file, the spec ticks and the evidence files as one commit, `docs: record review of <id>`. When loom-implement called this run, commit none of them: loom-implement commits them with the status change, the new task or the closing commit. In `do-nothing` nothing is committed. Do not change the spec status here; loom-implement sets it after a pass.

Without a work item id, print the report in chat only: the verdict, what was checked, the proof label of each acceptance item, the findings table and the proposals. Write no file and no evidence file.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode. Add the work item id when there is one. Start none of them yourself.

The first line is the recommended command. After a work item review, `loom-implement <id>` closes a passing item. A failing direct run writes no task: `loom-implement <id>` reviews the item again and writes it. After a passing direct run that read uncommitted work, ask the owner about committing those paths and recommend no closing command until they are committed, unless the finish value is `do-nothing`. The other lines are alternatives.

```
/loom-implement <id>
/loom-roadmap
/loom-interview
```
