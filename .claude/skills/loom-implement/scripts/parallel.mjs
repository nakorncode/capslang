// The parallel commands: ready, task-start, task-merge and task-drop.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { STAMPED, TASK_FILE, fail, frontmatter, gitRun, locate, pad, printOutput, readText, refOf, runVerify, saveText, statusLine, stop, unquote } from './shared.mjs';

// The parallel commands: tasks run side by side, each in a worktree beside the work item's, and join one at a time.
const DEFAULT_PARALLEL = 3;
const DONE_OR_DROPPED = ['done', 'dropped'];
const taskBranch = (id, number) => `loom-task/${id}/${pad(number)}`;
const taskWorktree = (root, id, number) => join(root, '.loom', 'worktrees', `${id}--${pad(number)}`);
const taskBranchExists = (id, number) => gitRun(['show-ref', '--verify', '--quiet', refOf(taskBranch(id, number))]).code === 0;
/** An owned path without a leading ./ or a trailing slash, for the overlap test. */
const normalPath = (path) => path.replace(/^\.\//, '').replace(/\/$/, '');
/** Whether two normalized owned paths are equal or one lies inside the other. */
const overlaps = (a, b) => a === b || a.startsWith(`${b}/`) || b.startsWith(`${a}/`);
const exitWith = (code, message) => {
  console.error(`loom: ${message}`);
  return code;
};

/** The main checkout root: the parent of the git common directory, which ends in .git in a normal repository. */
function mainRoot() {
  const common = gitRun(['rev-parse', '--git-common-dir']);
  if (common.code !== 0) return { error: `git rev-parse failed: ${common.text.trim()}` };
  return { root: dirname(resolve(common.stdout.trim())) };
}

/** The cap of tasks in flight: the parallel key of the config in the main checkout when it is a positive integer, else 3. */
function parallelCap(root) {
  const path = join(root, '.loom', 'config.json');
  if (!existsSync(path)) return DEFAULT_PARALLEL;
  try {
    const value = JSON.parse(readFileSync(path, 'utf8'))?.parallel;
    return Number.isInteger(value) && value > 0 ? value : DEFAULT_PARALLEL;
  } catch {
    return DEFAULT_PARALLEL;
  }
}

/** A bracketed, comma separated frontmatter list such as [a, b]; empty when it is missing or has no items. */
const listOf = (value = '') => value.replace(/^\s*\[/, '').replace(/\]\s*$/, '')
  .split(',').map((item) => unquote(item.trim())).filter(Boolean);

/** The task files of the work item under the current directory: number, status, blocked numbers and owned paths. */
function taskRecords(id) {
  const dir = join('docs', 'work', id, 'tasks');
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .map((name) => ({ name, match: name.match(TASK_FILE) }))
    .filter((entry) => entry.match)
    .map(({ name, match }) => {
      const meta = frontmatter(readText(join(dir, name)).lines)?.meta ?? {};
      return {
        number: Number(match[1]),
        status: meta.status ?? '',
        blocked: listOf(meta.blocked_by).map(Number),
        owns: listOf(meta.owns).map(normalPath),
      };
    })
    .sort((a, b) => a.number - b.number);
}

/**
 * The tasks that may start now, lowest number first, and the cap. A task may start when it is open, its blockers are
 * done or dropped, it has no task branch and its owned paths overlap neither the tasks in flight (claimed or with a
 * task branch) nor the tasks picked before it. The picks stop when the tasks in flight and the picks reach the cap.
 */
function readyPicks(id) {
  const main = mainRoot();
  if (main.error) return { error: main.error };
  const cap = parallelCap(main.root);
  const tasks = taskRecords(id);
  const byNumber = new Map(tasks.map((task) => [task.number, task]));
  const inFlight = tasks.filter((task) => task.status === 'claimed' || taskBranchExists(id, task.number));
  const busyPaths = inFlight.flatMap((task) => task.owns);
  const picks = [];
  for (const task of tasks) {
    if (picks.length + inFlight.length >= cap) break;
    if (task.status !== 'open' || inFlight.includes(task)) continue;
    if (!task.blocked.every((number) => DONE_OR_DROPPED.includes(byNumber.get(number)?.status))) continue;
    const taken = [...busyPaths, ...picks.flatMap((pick) => pick.owns)];
    if (task.owns.some((path) => taken.some((other) => overlaps(path, other)))) continue;
    picks.push(task);
  }
  return { root: main.root, cap, picks };
}

export function ready(id) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const found = readyPicks(id);
  if (found.error) return fail(found.error);
  const numbers = found.picks.map((task) => pad(task.number));
  console.log(`ready: ${numbers.length ? numbers.join(' ') : 'none'}`);
  console.log(`cap: ${found.cap}`);
  return 0;
}

export function taskStart(id, number) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const found = readyPicks(id);
  if (found.error) return fail(found.error);
  if (!found.picks.some((task) => task.number === number)) {
    return fail(`task ${pad(number)} of ${id} is not ready (not open, blocked, overlapping or over the cap); nothing changed`);
  }
  const task = locate(id, number);
  if (task.error) return fail(`${task.error}; nothing changed`);
  const branch = taskBranch(id, number);
  const worktree = taskWorktree(found.root, id, number);
  if (existsSync(worktree)) return fail(`${worktree} already exists; nothing changed`);
  const added = gitRun(['worktree', 'add', '-b', branch, worktree, refOf(`loom/${id}`)]);
  if (added.code !== 0) return fail(`git worktree add failed; nothing changed: ${added.text.trim()}`);
  const copy = join(worktree, task.path);
  const file = readText(copy);
  const doc = frontmatter(file.lines);
  const at = doc ? statusLine(file.lines, doc.end) : -1;
  if (at < 0) return fail(`task ${pad(number)} in ${worktree} has no status line; the worktree is kept`);
  file.lines[at] = 'status: claimed';
  saveText(copy, file);
  console.log(`loom: task ${pad(number)} started on ${branch} in ${worktree}`);
  return 0;
}

export function taskMerge(id, number) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const main = mainRoot();
  if (main.error) return fail(main.error);
  const branch = taskBranch(id, number);
  const worktree = taskWorktree(main.root, id, number);
  const here = gitRun(['symbolic-ref', '--short', '-q', 'HEAD']).stdout.trim();
  if (here !== `loom/${id}`) return fail(`run task-merge in the worktree of loom/${id}, not on ${here || 'a detached head'}; nothing merged`);
  if (!existsSync(worktree)) return fail(`task worktree ${worktree} is missing; nothing merged`);
  const status = gitRun(['status', '--porcelain', '--untracked-files=all'], worktree);
  if (status.code !== 0) return fail(`git status failed in ${worktree}; nothing merged: ${status.text.trim()}`);
  if (status.stdout.trim()) {
    return fail(`${worktree} holds uncommitted changes; nothing merged:\n${status.stdout.trimEnd()}`);
  }
  const found = locate(id, number, worktree);
  if (found.error) return fail(`${found.error}; nothing merged`);
  if (frontmatter(readText(found.path).lines)?.meta.status !== 'done') {
    return fail(`task ${pad(number)} in ${worktree} is not done; nothing merged`);
  }

  const rebased = gitRun(['rebase', `loom/${id}`], worktree);
  if (rebased.code !== 0) {
    const aborted = gitRun(['rebase', '--abort'], worktree);
    const tail = aborted.code === 0 ? 'the rebase was aborted' : `git rebase --abort failed: ${aborted.text.trim()}`;
    return exitWith(2, `git rebase loom/${id} stopped in ${worktree}; ${tail}; nothing merged`);
  }
  const verify = frontmatter(readText(found.path).lines)?.meta.verify;
  if (!verify) return fail(`task ${pad(number)} in ${worktree} has no verify field; nothing merged`);
  if (verify === 'none') {
    console.log(`loom: task ${pad(number)} has verify none; no run after the rebase`);
  } else {
    const run = runVerify(verify, worktree);
    if (run.code !== 0) {
      printOutput(run.lines);
      return exitWith(3, `task ${pad(number)} verify exited ${run.code} after the rebase; nothing merged`);
    }
  }

  const merged = gitRun(['merge', '--ff-only', branch]);
  if (merged.code !== 0) return stop(`git merge --ff-only ${branch} failed; nothing merged: ${merged.text.trim()}`);
  const removed = gitRun(['worktree', 'remove', worktree]);
  if (removed.code !== 0) return stop(`${branch} is merged, but git refused to remove ${worktree}: ${removed.text.trim()}`);
  const deleted = gitRun(['branch', '-d', branch]);
  if (deleted.code !== 0) return stop(`${branch} is merged, but git branch -d failed: ${deleted.text.trim()}`);
  console.log(`loom: merged ${branch} into loom/${id}; removed ${worktree}`);
  return 0;
}

export function taskDrop(id, number) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const main = mainRoot();
  if (main.error) return fail(main.error);
  const branch = taskBranch(id, number);
  const worktree = taskWorktree(main.root, id, number);
  const hasWorktree = existsSync(worktree);
  const hasBranch = taskBranchExists(id, number);
  if (!hasWorktree && !hasBranch) return fail(`task ${pad(number)} of ${id} has neither a worktree nor a branch; nothing changed`);
  if (hasWorktree) {
    const removed = gitRun(['worktree', 'remove', '--force', worktree]);
    if (removed.code !== 0) return fail(`git refused to remove ${worktree}; nothing changed: ${removed.text.trim()}`);
    console.log(`loom: removed worktree ${worktree}`);
  }
  if (hasBranch) {
    const deleted = gitRun(['branch', '-D', branch]);
    if (deleted.code !== 0) return fail(`git branch -D ${branch} failed: ${deleted.text.trim()}`);
    console.log(`loom: deleted branch ${branch}`);
  }
  return 0;
}
