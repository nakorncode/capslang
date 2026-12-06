#!/usr/bin/env node
// loom action script. This entry file and the modules beside it, with no dependencies beyond Node.
// Run from the repository or worktree root.
//   node skills/loom-implement/scripts/loom.mjs verify <work-item-id> <task-number> [--red]
//                                   run the task's verify command in the current directory and keep its last
//                                   200 output lines; on exit 0 append a green block under Evidence and set the
//                                   task done; with --red a failing run is appended and the status is left alone
//   node skills/loom-implement/scripts/loom.mjs trim <work-item-id>
//                                   for a done item with a report: copy the Evidence blocks of each task that a
//                                   ran row names into evidence/task-NN.md, rewrite the row, then delete tasks/,
//                                   interview.md and review.md
//   node skills/loom-implement/scripts/loom.mjs create item <slug> [--at YYYYMMDD-HHmm]
//                                   write docs/work/<id>/spec.md from the spec template, with its id and created
//                                   time set; <id> is YYYYMMDD-HHmm-<slug>, from --at or from the local time
//   node skills/loom-implement/scripts/loom.mjs create task <work-item-id> <slug>
//                                   write tasks/NN-<slug>.md from the task template; NN is one above the highest
//                                   two-figure prefix in tasks/
//   node skills/loom-implement/scripts/loom.mjs create decision <slug> [--work <work-item-id>] [--at YYYYMMDD-HHmm]
//                                   write docs/decisions/<id>.md from the decision template; work_item is none
//                                   unless --work is given
//   node skills/loom-implement/scripts/loom.mjs report <work-item-id> [--force]
//                                   write docs/work/<id>/report.md from the report template: the Proof rows of
//                                   review.md verbatim and a TODO line for each prose section; needs a review
//                                   whose verdict is pass; an existing report stays unless --force
//   node skills/loom-implement/scripts/loom.mjs close <work-item-id> [--no-commit]
//                                   refuse unless the item is ready to close; set the spec done, run the roadmap
//                                   (when present), index and check validators, commit docs: close <id>, trim the
//                                   item and commit docs: trim <id>; with --no-commit stop after the check
//   node skills/loom-implement/scripts/loom.mjs finish <work-item-id> [--mode <value>] [--no-push]
//                                   the hand-over of a closed item, run from the main checkout; the value is --mode
//                                   or the finish key of .loom/config.json: do-nothing, commit-branch,
//                                   commit-branch-merge or commit-branch-merge-push; the merges hold .loom/merge.lock
//                                   and fast-forward the default branch only, rebasing the work branch first when the
//                                   default branch has moved; exit 2 names a stop that needs the owner
//   node skills/loom-implement/scripts/loom.mjs ready <work-item-id>
//                                   run in the work item's worktree: print the tasks that may start now, lowest
//                                   number first, then the cap (the parallel key of .loom/config.json, default 3)
//   node skills/loom-implement/scripts/loom.mjs task-start <work-item-id> <task-number>
//                                   run in the work item's worktree: start a ready task in its own worktree,
//                                   .loom/worktrees/<id>--NN on branch loom-task/<id>/NN, and mark it claimed there
//   node skills/loom-implement/scripts/loom.mjs task-merge <work-item-id> <task-number>
//                                   rebase the task onto the work branch in its worktree, rerun its verify, then
//                                   fast-forward the work branch; exit 2 on a conflict, 3 on a failed verify
//   node skills/loom-implement/scripts/loom.mjs task-drop <work-item-id> <task-number>
//                                   force-remove the task's worktree and delete its branch with -D
//   node skills/loom-implement/scripts/loom.mjs checks <work-item-id>
//                                   run in the work item's worktree root: run the typecheck and suite commands of
//                                   .loom/config.json that are set, keep each one's last 200 output lines; when all
//                                   exit 0 write evidence/typecheck.md and evidence/suite.md (only those that ran);
//                                   a failing command prints its output and exits 1, and nothing is written
import { checksItem } from './checks.mjs';
import { CREATE_FORMS, create } from './create.mjs';
import { finishArgs, finishItem } from './finish.mjs';
import { ready, taskDrop, taskMerge, taskStart } from './parallel.mjs';
import { closeItem, reportItem } from './report-close.mjs';
import { trimItem, verifyTask } from './verify-trim.mjs';

// The verify command runs in the current directory: Windows must not take a program from it.
process.env.NoDefaultCurrentDirectoryInExePath = '1';

function main(argv) {
  const [command, ...rest] = argv;
  if (command === 'create') return create(rest);
  if (command === 'finish') {
    const parsed = finishArgs(rest);
    if (parsed) return finishItem(parsed);
  }
  const flags = rest.filter((arg) => arg.startsWith('--'));
  const args = rest.filter((arg) => !arg.startsWith('--'));
  if (command === 'verify' && args.length === 2 && /^\d+$/.test(args[1]) && flags.every((flag) => flag === '--red'))
    return verifyTask(args[0], Number(args[1]), flags.includes('--red'));
  if (command === 'trim' && args.length === 1 && !flags.length) return trimItem(args[0]);
  if (command === 'report' && args.length === 1 && flags.every((flag) => flag === '--force'))
    return reportItem(args[0], flags.includes('--force'));
  if (command === 'close' && args.length === 1 && flags.every((flag) => flag === '--no-commit'))
    return closeItem(args[0], flags.includes('--no-commit'));
  if (command === 'ready' && args.length === 1 && !flags.length) return ready(args[0]);
  if (command === 'task-start' && args.length === 2 && /^\d+$/.test(args[1]) && !flags.length)
    return taskStart(args[0], Number(args[1]));
  if (command === 'task-merge' && args.length === 2 && /^\d+$/.test(args[1]) && !flags.length)
    return taskMerge(args[0], Number(args[1]));
  if (command === 'task-drop' && args.length === 2 && /^\d+$/.test(args[1]) && !flags.length)
    return taskDrop(args[0], Number(args[1]));
  if (command === 'checks' && args.length === 1 && !flags.length) return checksItem(args[0]);
  console.error('usage: loom.mjs verify <work-item-id> <task-number> [--red] | trim <work-item-id> | '
    + `report <work-item-id> [--force] | close <work-item-id> [--no-commit] | `
    + `finish <work-item-id> [--mode <value>] [--no-push] | ready <work-item-id> | `
    + `task-start <work-item-id> <task-number> | task-merge <work-item-id> <task-number> | `
    + `task-drop <work-item-id> <task-number> | checks <work-item-id> | ${CREATE_FORMS}`);
  return 1;
}

process.exitCode = main(process.argv.slice(2));
