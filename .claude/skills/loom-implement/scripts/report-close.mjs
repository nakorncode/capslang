// The report and close commands: writes report.md from the review, and closes a work item with its commits.
import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { PROOF_HEADER, STAMPED, TASK_FILE, cellsOf, commitPaths, echo, fail, frontmatter, gitPath, gitRun, isTableRow, isoLocal, proposedDecisions, readText, saveText, scan, statusLine, validator } from './shared.mjs';
import { trimItem } from './verify-trim.mjs';

/** The data rows, verbatim, of the table under the Proof heading of review.md; null when it has no Proof table. */
function proofTable(lines) {
  const { headings } = scan(lines);
  const at = headings.findIndex((heading) => heading.name === 'Proof');
  if (at < 0) return null;
  const from = headings[at].at + 1;
  const to = at + 1 < headings.length ? headings[at + 1].at : lines.length;
  const header = lines.findIndex((line, i) => i >= from && i < to && isTableRow(line)
    && cellsOf(line).join('|') === PROOF_HEADER);
  if (header < 0) return null;
  const rows = [];
  for (let i = header + 1; i < to && isTableRow(lines[i]); i++) {
    if (cellsOf(lines[i]).every((cell) => /^:?-{3,}:?$/.test(cell))) continue;
    rows.push(lines[i]);
  }
  return rows;
}

/** The text of the first level-one heading after the frontmatter; undefined when there is none. */
const titleOf = (lines, end) => lines.slice(end + 1).find((line) => line.startsWith('# '))?.slice(2).trim();

/** The lines of report.md: the frontmatter, the title, the Proof rows and a TODO line for each prose section. */
function reportLines(id, created, title, rows, decisions) {
  const todo = (hint) => `TODO: ${hint}`;
  const unsure = decisions.length
    ? decisions.flatMap((decision) => [
      `- ${decision.number}: ${decision.text}`,
      todo('what it costs if this choice is wrong'),
    ])
    : ['None.'];
  return [
    '---', `work_item: ${id}`, `created: ${created}`, '---', '',
    `# Report: ${title}`, '',
    '## Result', '', todo('two to five plain sentences for an owner, and what is not done yet'), '',
    '## Try it', '', todo('numbered steps the owner can follow, with the command or page and what to see'), '',
    '## Proof', '', '| Acceptance | Proof | Evidence |', '|---|---|---|', ...rows, '',
    '## Unsure choices', '', ...unsure, '',
    '## Undo', '', todo('the commit or commits to revert, or the steps that undo this work'), '',
    '## Needs you', '', todo('every person row and each command the owner must run, or None'), '',
    '## Lessons', '', todo('two lines: what slowed the work and what should change, or None'), '',
  ];
}

export function reportItem(id, force) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const folder = join('docs', 'work', id);
  const reviewPath = join(folder, 'review.md');
  const specPath = join(folder, 'spec.md');
  const reportPath = join(folder, 'report.md');
  if (!existsSync(reviewPath)) return fail(`${reviewPath} is missing; nothing written`);
  const review = readText(reviewPath);
  const reviewDoc = frontmatter(review.lines);
  if (!reviewDoc || reviewDoc.meta.verdict !== 'pass')
    return fail(`${reviewPath} verdict is not pass; nothing written`);
  if (!existsSync(specPath)) return fail(`${specPath} is missing; nothing written`);
  const spec = readText(specPath);
  const specDoc = frontmatter(spec.lines);
  if (!specDoc) return fail(`${specPath} has no frontmatter; nothing written`);
  const title = titleOf(spec.lines, specDoc.end);
  if (!title) return fail(`${specPath} has no # heading; nothing written`);
  const rows = proofTable(review.lines);
  if (!rows) return fail(`${reviewPath} has no Proof table; nothing written`);
  if (existsSync(reportPath) && !force)
    return fail(`${reportPath} already exists; nothing written (use --force to replace it)`);
  const lines = reportLines(id, isoLocal(new Date()), title, rows, proposedDecisions(spec.lines));
  saveText(reportPath, { bom: '', eol: '\n', lines });
  console.log(`loom: wrote ${reportPath}`);
  return 0;
}

/** Whether a path that git status lists belongs to the review record of the work item. */
function inRecord(path, id) {
  const folder = `docs/work/${id}/`;
  if ([`${folder}review.md`, `${folder}spec.md`, `${folder}report.md`].includes(path)) return true;
  if (path.startsWith(`${folder}evidence/`)) return true;
  return ['docs/ROADMAP.md', 'docs/work/INDEX.md', 'docs/decisions/INDEX.md'].includes(path);
}

/** Sets the frontmatter status line of a spec, and nothing else. */
function setStatus(path, value) {
  const file = readText(path);
  const doc = frontmatter(file.lines);
  file.lines[statusLine(file.lines, doc.end)] = `status: ${value}`;
  saveText(path, file);
}

export function closeItem(id, noCommit) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const folder = join('docs', 'work', id);
  const specPath = join(folder, 'spec.md');
  const reviewPath = join(folder, 'review.md');
  const reportPath = join(folder, 'report.md');
  if (!existsSync(specPath)) return fail(`${specPath} is missing; nothing changed`);
  const specDoc = frontmatter(readText(specPath).lines);
  if (!specDoc || specDoc.meta.status !== 'active') return fail(`${id} is not active; nothing changed`);

  const tasksDir = join(folder, 'tasks');
  const unfinished = existsSync(tasksDir)
    ? readdirSync(tasksDir).filter((name) => {
      if (!TASK_FILE.test(name)) return false;
      const doc = frontmatter(readText(join(tasksDir, name)).lines);
      return !doc || !['done', 'dropped'].includes(doc.meta.status);
    })
    : [];
  if (unfinished.length) return fail(`tasks are neither done nor dropped: ${unfinished.join(', ')}; nothing changed`);

  if (!existsSync(reviewPath)) return fail(`${reviewPath} is missing; nothing changed`);
  const reviewDoc = frontmatter(readText(reviewPath).lines);
  if (!reviewDoc || reviewDoc.meta.verdict !== 'pass')
    return fail(`${reviewPath} verdict is not pass; nothing changed`);
  if (!existsSync(reportPath)) return fail(`${reportPath} is missing; nothing changed`);
  const todo = readText(reportPath).lines.filter((line) => line.startsWith('TODO'));
  if (todo.length) return fail(`${reportPath} still has ${todo.length} TODO line(s); nothing changed`);

  const status = gitRun(['status', '--porcelain', '--untracked-files=all']);
  if (status.code !== 0) return fail(`git status failed; nothing changed: ${status.text.trim()}`);
  const others = status.stdout.split(/\r?\n/).filter(Boolean)
    .map((line) => line.slice(3).split(' -> ').pop())
    .filter((path) => !inRecord(path, id));
  if (others.length)
    return fail(`uncommitted changes outside the review record: ${others.join(', ')}; nothing changed`);

  setStatus(specPath, 'done');
  const roadmap = existsSync(join('docs', 'ROADMAP.md'));
  const steps = [...(roadmap ? ['roadmap'] : []), 'index', 'check'];
  for (const step of steps) {
    const result = validator(step);
    if (result.code !== 0) {
      setStatus(specPath, 'active');
      echo(result.text);
      return fail(`validate ${step} exited ${result.code}; spec status restored to active; nothing committed`);
    }
  }
  if (noCommit) {
    console.log(`loom: ${id} is closed in the working tree and checked; nothing was committed or trimmed`);
    return 0;
  }

  const record = [reviewPath, specPath];
  if (roadmap) record.push(join('docs', 'ROADMAP.md'));
  if (existsSync(join(folder, 'evidence'))) record.push(join(folder, 'evidence'));
  record.push(reportPath);
  for (const page of [join('docs', 'work', 'INDEX.md'), join('docs', 'decisions', 'INDEX.md')]) {
    if (existsSync(page)) record.push(page);
  }
  const closed = commitPaths(record.map(gitPath), `docs: close ${id}`);
  if (closed !== 0) return closed;

  const trimmed = trimItem(id);
  if (trimmed !== 0) return trimmed;
  const after = validator('check');
  if (after.code !== 0) {
    echo(after.text);
    return fail(`validate check exited ${after.code} after the trim; nothing trimmed is committed`);
  }
  const trimCommit = commitPaths([gitPath(folder)], `docs: trim ${id}`, true);
  if (trimCommit !== 0) return trimCommit;
  console.log(`loom: closed ${id}`);
  return 0;
}
