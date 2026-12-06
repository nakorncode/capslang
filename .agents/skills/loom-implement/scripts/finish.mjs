// The finish command: the hand-over of a closed work item, with its rebase and merge steps.
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { STAMPED, commitPaths, echo, fail, frontmatter, gitPath, gitRun, isoLocal, printOutput, proposedDecisions, readText, refOf, runVerify, saveText, stop, validator, validatorIn } from './shared.mjs';

// The finish command: the hand-over of a closed work item, section 5 of the implement skill.
const MODES = ['do-nothing', 'commit-branch', 'commit-branch-merge', 'commit-branch-merge-push'];
const DEFAULT_MODE = 'commit-branch';
const OWNER_PATHS = ['docs/work/INDEX.md', 'docs/decisions/INDEX.md', 'docs/ROADMAP.md'];

/** The arguments of finish: one work item id, --mode with its value, and --no-push; null when they do not fit. */
export function finishArgs(rest) {
  const args = [];
  let mode;
  let noPush = false;
  for (let at = 0; at < rest.length; at++) {
    const arg = rest[at];
    if (arg === '--no-push') noPush = true;
    else if (arg === '--mode' && rest[at + 1] !== undefined && !rest[at + 1].startsWith('--')) mode = rest[++at];
    else if (arg.startsWith('--')) return null;
    else args.push(arg);
  }
  return args.length === 1 ? { id: args[0], mode, noPush } : null;
}

/** The finish value of .loom/config.json; the default when the file or the key is missing. */
function configMode() {
  const path = join('.loom', 'config.json');
  if (!existsSync(path)) return { mode: DEFAULT_MODE };
  try {
    return { mode: JSON.parse(readFileSync(path, 'utf8'))?.finish ?? DEFAULT_MODE };
  } catch (error) {
    return { error: `${path} cannot be read: ${error.message}` };
  }
}

/** The hash and subject of the closing commit of a work item on its branch; null when there is none. */
function closingOf(id, branch) {
  const log = gitRun(['log', '--format=%H%x09%s', refOf(branch)]);
  if (log.code !== 0) return null;
  for (const line of log.stdout.split(/\r?\n/)) {
    const [hash, ...subject] = line.split('\t');
    if (subject.join('\t') === `docs: close ${id}`) return hash;
  }
  return null;
}

/** The remote to use: origin when there is one, else the first remote; undefined when there is none. */
function remoteName() {
  const names = gitRun(['remote']).stdout.split(/\r?\n/).filter(Boolean);
  return names.includes('origin') ? 'origin' : names[0];
}

/** The default branch: the one the remote's head names, else the only local main or master. */
function defaultBranch(remote) {
  if (remote) {
    const head = gitRun(['symbolic-ref', '-q', `refs/remotes/${remote}/HEAD`]);
    if (head.code === 0) return { name: head.stdout.trim().slice(`refs/remotes/${remote}/`.length) };
  }
  const local = ['main', 'master'].filter((name) => gitRun(['show-ref', '--verify', '--quiet', refOf(name)]).code === 0);
  if (local.length !== 1) {
    return { error: `cannot name the default branch: ${local.length ? 'both main and master exist' : 'neither main nor master exists'}` };
  }
  return { name: local[0] };
}

/** The abbreviated hashes of a range, oldest first; an error text when git fails. */
function hashesBetween(range, dir) {
  const log = gitRun(['log', '--reverse', '--format=%h', range], dir);
  if (log.code !== 0) return { error: log.text.trim() };
  return { hashes: log.stdout.split(/\r?\n/).filter(Boolean) };
}

/** Writes the questions file of a work item in `dir` and commits it alone; null on success, else the error. */
function recordQuestions(id, decisions, range, dir) {
  const commits = hashesBetween(range, dir);
  if (commits.error) return `git log ${range} failed: ${commits.error}`;
  const folder = join('docs', 'work', id);
  const rows = decisions.map((decision) => `| ${decision.text.replace(/\|/g, '\\|')} | ${id} | open |`);
  const lines = ['---', `work_item: ${id}`, `created: ${isoLocal(new Date())}`, '---', '',
    `# Questions: ${id}`, '', '| Decision | Work | Status |', '|---|---|---|', ...rows, '',
    `Commits: ${commits.hashes.join(' ')}`, ''];
  saveText(join(dir, folder, 'questions.md'), { bom: '', eol: '\n', lines });
  const committed = commitPaths([gitPath(join(folder, 'questions.md'))], `docs: record the questions of ${id}`, false, dir);
  return committed === 0 ? null : 'the questions file could not be committed';
}

/** The base of the work: the base field of the review in the closing commit, else the merge-base with the default branch. */
function workBase(id, branch, closing) {
  const review = gitRun(['show', `${closing}:${gitPath(join('docs', 'work', id, 'review.md'))}`]);
  const base = review.code === 0 ? frontmatter(review.stdout.split(/\r?\n/))?.meta.base : undefined;
  if (base) return { base };
  const picked = defaultBranch(remoteName());
  if (picked.error) return { error: picked.error };
  const found = gitRun(['merge-base', refOf(branch), refOf(picked.name)]);
  if (found.code !== 0) return { error: `git merge-base failed: ${found.text.trim()}` };
  return { base: found.stdout.trim() };
}

/** do-nothing: names the worktree and lists what git status shows in it; changes nothing. */
function doNothing(worktree) {
  if (!existsSync(worktree)) return fail(`worktree ${worktree} is missing; nothing changed`);
  const status = gitRun(['status', '--porcelain', '--untracked-files=all'], worktree);
  if (status.code !== 0) return fail(`git status failed in ${worktree}: ${status.text.trim()}`);
  console.log(`loom: worktree ${worktree}`);
  for (const line of status.stdout.split(/\r?\n/).filter(Boolean)) console.log(line);
  return 0;
}

/** The lines that tell the owner how to finish a removal git refused: leave the folder first, and delete the branch once merged. */
function cleanupHelp(worktree, branch, merged) {
  const lines = [`leave ${worktree} (no shell or editor may be inside it), then run:`, `  git worktree remove ${worktree}`];
  if (merged) lines.push(`  git branch -d ${branch}`);
  return lines.join('\n');
}

/** commit-branch: the questions file on the branch when needed, then a plain removal of the worktree. */
function commitBranch(id, specLines, worktree, closing) {
  if (!existsSync(worktree)) return fail(`worktree ${worktree} is missing; nothing changed`);
  const branch = `loom/${id}`;
  const decisions = proposedDecisions(specLines);
  if (decisions.length) {
    const base = workBase(id, branch, closing);
    if (base.error) return fail(`${base.error}; nothing changed`);
    const head = gitRun(['rev-parse', 'HEAD'], worktree).stdout.trim();
    const error = recordQuestions(id, decisions, `${base.base}..${head}`, worktree);
    if (error) return fail(`${error}; the worktree is kept`);
  }
  const removed = gitRun(['worktree', 'remove', worktree]);
  if (removed.code !== 0)
    return stop(`git refused to remove ${worktree}; ${branch} is kept: ${removed.text.trim()}\n${cleanupHelp(worktree, branch, false)}`);
  console.log(`loom: removed ${worktree}; ${branch} is kept`);
  const remote = remoteName();
  if (remote) console.log(`loom: push and open the pull request with: git push -u ${remote} ${branch}`);
  else console.log(`loom: no remote; ${branch} stays in this repository for the owner`);
  return 0;
}

/** Prints the push command for the owner and the commits it would publish, when the remote has the default branch. */
function printPublish(remote, main) {
  console.log(`loom: push with: git push ${remote} ${main}`);
  const remoteRef = `refs/remotes/${remote}/${main}`;
  if (gitRun(['show-ref', '--verify', '--quiet', remoteRef]).code !== 0) return;
  console.log('loom: commits it would publish:');
  echo(gitRun(['log', '--oneline', `${remoteRef}..${refOf(main)}`]).stdout);
}

/** Whether a path changed after the closing commit is allowed to be merged: the item's folder or a generated page. */
const inScope = (path, id) => path.startsWith(`docs/work/${id}/`) || OWNER_PATHS.includes(path);

/** The merge in the main checkout, from the switch to the removal of the branch; the tips, or the error to report. */
function mergeSteps(id, main, worktree, decisions) {
  const branch = `loom/${id}`;
  const broke = (message, merged) => ({
    error: `${message}\n${merged ? `${main} already holds the work once the merge has run` : `${branch} still holds the work`}; `
      + `${branch} is kept`,
  });
  const tip = gitRun(['rev-parse', refOf(main)]).stdout.trim();
  const switched = gitRun(['switch', main]);
  if (switched.code !== 0) return broke(`git switch ${main} failed: ${switched.text.trim()}`, false);
  const merged = gitRun(['merge', '--ff-only', branch]);
  if (merged.code !== 0) return broke(`git merge --ff-only ${branch} failed: ${merged.text.trim()}`, false);
  const newTip = gitRun(['rev-parse', 'HEAD']).stdout.trim();
  if (decisions.length) {
    const error = recordQuestions(id, decisions, `${tip}..${newTip}`, '.');
    if (error) return broke(error, true);
  }
  const check = validator('check');
  if (check.code !== 0) return broke(`node .loom/validate.mjs check exited ${check.code}:\n${check.text.trimEnd()}`, true);
  if (existsSync(worktree)) {
    const removed = gitRun(['worktree', 'remove', worktree]);
    if (removed.code !== 0)
      return broke(`git refused to remove ${worktree}: ${removed.text.trim()}\n${cleanupHelp(worktree, branch, true)}`, true);
  }
  const deleted = gitRun(['branch', '-d', branch]);
  if (deleted.code !== 0) return broke(`git branch -d ${branch} failed: ${deleted.text.trim()}`, true);
  return { tip, newTip };
}

const INDEX_PAGES = ['docs/work/INDEX.md', 'docs/decisions/INDEX.md'];

/** The paths that git lists as unmerged in `dir`. */
const unmergedIn = (dir) => gitRun(['diff', '--name-only', '--diff-filter=U'], dir).stdout.split(/\r?\n/).filter(Boolean);

/** The index pages that git status lists as changed in `dir`. */
const changedPages = (dir) => gitRun(['status', '--porcelain', '--', ...INDEX_PAGES], dir).stdout
  .split(/\r?\n/).filter(Boolean).map((line) => line.slice(3).split(' -> ').pop());

/** Aborts the rebase that stopped in `dir`, so the work branch is as it was, and returns the stop message. */
function abortRebase(branch, dir, reason) {
  const aborted = gitRun(['rebase', '--abort'], dir);
  const tail = aborted.code === 0
    ? `the rebase was aborted and ${branch} is as it was`
    : `git rebase --abort failed: ${aborted.text.trim()}`;
  return `${reason}; ${tail}; nothing merged`;
}

/** The checks after a rebase in `dir`: the indexes, the check, and each task's verify from the closing commit. Null when all pass. */
function checkRebased(id, branch, dir) {
  const index = validatorIn(dir, 'index');
  if (index.code !== 0) {
    echo(index.text);
    return `node .loom/validate.mjs index exited ${index.code} after the rebase`;
  }
  const pages = changedPages(dir);
  if (pages.length) {
    const committed = commitPaths(pages, 'docs: regenerate the indexes', false, dir);
    if (committed !== 0) return 'the regenerated indexes could not be committed after the rebase';
  }
  const check = validatorIn(dir, 'check');
  if (check.code !== 0) {
    echo(check.text);
    return `node .loom/validate.mjs check exited ${check.code} after the rebase`;
  }
  const closing = closingOf(id, branch);
  if (!closing) return `${branch} has no commit "docs: close ${id}" after the rebase`;
  const listed = gitRun(['ls-tree', '--name-only', closing, '--', `docs/work/${id}/tasks/`]);
  if (listed.code !== 0) return `git ls-tree failed after the rebase: ${listed.text.trim()}`;
  for (const path of listed.stdout.split(/\r?\n/).filter(Boolean)) {
    const shown = gitRun(['show', `${closing}:${path}`]);
    if (shown.code !== 0) return `git show ${closing}:${path} failed: ${shown.text.trim()}`;
    const doc = frontmatter(shown.stdout.split(/\r?\n/));
    if (doc?.meta.status === 'dropped') continue;
    if (!doc?.meta.verify) return `${path} at ${closing} has no verify field`;
    if (doc.meta.verify === 'none') {
      console.log(`loom: ${path} has verify none; no run after the rebase`);
      continue;
    }
    const run = runVerify(doc.meta.verify, dir);
    if (run.code !== 0) {
      printOutput(run.lines);
      return `verify of ${path} exited ${run.code} after the rebase`;
    }
    console.log(`loom: verify of ${path} passed after the rebase`);
  }
  return null;
}

/**
 * The rebase rule of the implement skill, run with the lock held: rebases the work branch onto main in the worktree.
 * Returns the stop message, or null when the branch now holds main and its checks pass.
 */
function rebaseWork(id, main, worktree) {
  const branch = `loom/${id}`;
  if (!existsSync(worktree)) return `worktree ${worktree} is missing, so ${branch} cannot be rebased; nothing merged`;
  let step = gitRun(['rebase', main], worktree);
  while (step.code !== 0) {
    const conflicts = unmergedIn(worktree);
    if (!conflicts.length || !conflicts.every((path) => INDEX_PAGES.includes(path))) {
      const named = conflicts.length ? conflicts.join(', ') : step.text.trim();
      return abortRebase(branch, worktree, `git rebase ${main} stopped on ${named}`);
    }
    const index = validatorIn(worktree, 'index');
    if (index.code !== 0) {
      return abortRebase(branch, worktree, `node .loom/validate.mjs index exited ${index.code} during the rebase`);
    }
    const added = gitRun(['add', '--', ...INDEX_PAGES.filter((path) => existsSync(join(worktree, path)))], worktree);
    if (added.code !== 0) return abortRebase(branch, worktree, `git add failed during the rebase: ${added.text.trim()}`);
    step = gitRun(['rebase', '--continue'], worktree);
  }
  const failed = checkRebased(id, branch, worktree);
  return failed ? `${failed}; the default branch is untouched and ${branch} is kept; nothing merged` : null;
}

/** The merging values: safety stops first, then the lock, the merge and the optional push. */
function mergeItem(id, specLines, worktree, mode, noPush, closing) {
  const branch = `loom/${id}`;
  const remote = remoteName();
  if (mode === 'commit-branch-merge-push' && !remote) return stop('the push value needs a remote; nothing merged');
  const picked = defaultBranch(remote);
  if (picked.error) return stop(`${picked.error}; nothing merged`);
  const main = picked.name;
  if (remote) {
    const fetched = gitRun(['fetch', remote]);
    if (fetched.code !== 0) return stop(`git fetch ${remote} failed; nothing merged: ${fetched.text.trim()}`);
    const remoteRef = `refs/remotes/${remote}/${main}`;
    if (gitRun(['show-ref', '--verify', '--quiet', remoteRef]).code === 0) {
      const behind = gitRun(['rev-list', '--count', `${refOf(main)}..${remoteRef}`]);
      if (behind.code !== 0) return fail(`git rev-list failed; nothing merged: ${behind.text.trim()}`);
      if (Number(behind.stdout) > 0) return stop(`${main} is behind ${remote}/${main}; nothing merged`);
    }
  }

  if (existsSync(worktree)) {
    const status = gitRun(['status', '--porcelain', '--untracked-files=all'], worktree);
    if (status.code !== 0) return fail(`git status failed in ${worktree}; nothing merged: ${status.text.trim()}`);
    if (status.stdout.trim()) {
      return stop(`${worktree} holds uncommitted changes, which a merge would leave out; nothing merged:\n${status.stdout.trimEnd()}`);
    }
  }

  const later = gitRun(['log', '--format=%H', `${closing}..${refOf(branch)}`]);
  if (later.code !== 0) return fail(`git log failed; nothing merged: ${later.text.trim()}`);
  const outside = [];
  for (const hash of later.stdout.split(/\r?\n/).filter(Boolean)) {
    const changed = gitRun(['diff-tree', '--no-commit-id', '--name-only', '-r', hash]);
    if (changed.code !== 0) return fail(`git diff-tree failed; nothing merged: ${changed.text.trim()}`);
    for (const path of changed.stdout.split(/\r?\n/).filter(Boolean)) {
      if (!inScope(path, id)) outside.push(`${hash.slice(0, 7)} ${path}`);
    }
  }
  if (outside.length) {
    return stop(`${branch} changes paths outside the work item after its closing commit; nothing merged: ${outside.join(', ')}`);
  }

  const email = gitRun(['config', 'user.email']).stdout.trim();
  const authors = gitRun(['log', '--format=%h %ae', `${refOf(main)}..${refOf(branch)}`]);
  if (authors.code !== 0) return fail(`git log failed; nothing merged: ${authors.text.trim()}`);
  const foreign = authors.stdout.split(/\r?\n/).filter(Boolean).filter((line) => line.split(' ')[1] !== email);
  if (foreign.length) {
    return stop(`${branch} holds commits by another author email; nothing merged: ${foreign.join(', ')}`);
  }

  if (mode === 'commit-branch-merge-push') {
    const remoteRef = `refs/remotes/${remote}/${main}`;
    if (gitRun(['show-ref', '--verify', '--quiet', remoteRef]).code !== 0) {
      return stop(`${remote} has no ${main}; nothing merged`);
    }
    const unpublished = gitRun(['log', '--format=%h %s', `${remoteRef}..${refOf(main)}`]);
    if (unpublished.code !== 0) return fail(`git log failed; nothing merged: ${unpublished.text.trim()}`);
    if (unpublished.stdout.trim()) {
      return stop(`${main} has commits that ${remote}/${main} lacks; the push would publish unreviewed work; nothing merged:\n${unpublished.stdout.trimEnd()}`);
    }
  }

  const lock = join('.loom', 'merge.lock');
  try {
    writeFileSync(lock, `${id}\n${new Date().toISOString()}\n`, { flag: 'wx' });
  } catch (error) {
    if (error.code === 'EEXIST') return stop(`${lock} already exists, so another merge may be running; remove it after checking; nothing merged`);
    return fail(`cannot create ${lock}: ${error.message}; nothing merged`);
  }
  let outcome;
  try {
    const moved = gitRun(['merge-base', '--is-ancestor', refOf(main), refOf(branch)]).code !== 0;
    const failed = moved ? rebaseWork(id, main, worktree) : null;
    outcome = failed ? { error: failed } : mergeSteps(id, main, worktree, proposedDecisions(specLines));
  } finally {
    rmSync(lock, { force: true });
  }
  if (outcome.error) return stop(outcome.error);

  console.log(`loom: merged ${branch} into ${main}; commits now on ${main}:`);
  echo(gitRun(['log', '--oneline', `${outcome.tip}..${refOf(main)}`]).stdout);
  if (!remote) {
    console.log(`loom: no remote; ${main} is local only`);
    return 0;
  }
  if (mode === 'commit-branch-merge' || noPush) {
    printPublish(remote, main);
    return 0;
  }
  const pushed = gitRun(['push', remote, main]);
  if (pushed.code !== 0) return stop(`git push ${remote} ${main} failed; the merge is in place: ${pushed.text.trim()}`);
  console.log(`loom: pushed ${main} to ${remote}`);
  return 0;
}

/** The finish command: checks the value, the closed item on its branch, then runs the value. */
export function finishItem({ id, mode: given, noPush }) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  let mode = given;
  if (mode === undefined) {
    const config = configMode();
    if (config.error) return fail(`${config.error}; nothing changed`);
    mode = config.mode;
  }
  if (!MODES.includes(mode)) return fail(`finish value must be one of ${MODES.join(', ')}, not ${mode}; nothing changed`);
  const branch = `loom/${id}`;
  if (gitRun(['show-ref', '--verify', '--quiet', refOf(branch)]).code !== 0) {
    return fail(`branch ${branch} is missing; nothing changed`);
  }
  const worktree = join('.loom', 'worktrees', id);
  if (mode === 'do-nothing') {
    // A do-nothing run commits nothing, so the done spec is in the worktree and not on the branch.
    const saved = join(worktree, 'docs', 'work', id, 'spec.md');
    const doc = existsSync(saved) ? frontmatter(readText(saved).lines) : null;
    if (!doc || doc.meta.status !== 'done') return fail(`${id} is not done in ${worktree}; nothing changed`);
    return doNothing(worktree);
  }
  const specPath = gitPath(join('docs', 'work', id, 'spec.md'));
  const shown = gitRun(['show', `${branch}:${specPath}`]);
  if (shown.code !== 0) return fail(`${branch} has no ${specPath}; nothing changed`);
  const specLines = shown.stdout.split(/\r?\n/);
  const spec = frontmatter(specLines);
  if (!spec || spec.meta.status !== 'done') return fail(`${id} is not done on ${branch}; nothing changed`);
  const closing = closingOf(id, branch);
  if (!closing) return fail(`${branch} has no commit "docs: close ${id}"; nothing changed`);
  if (mode === 'commit-branch') return commitBranch(id, specLines, worktree, closing);
  return mergeItem(id, specLines, worktree, mode, noPush, closing);
}
