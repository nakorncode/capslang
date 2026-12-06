// The verify and trim commands: runs a task's verify command and writes its evidence block, and moves the evidence of a done item into evidence/.
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { PROOF_HEADER, STAMPED, fail, frontmatter, locate, printOutput, readText, renderBlock, runVerify, saveText, scan, statusLine } from './shared.mjs';

const evidenceBlocks = (lines) => scan(lines).blocks.filter((block) => block.section === 'Evidence');

// The line that a task with verify none writes under Evidence in place of a run.
export const NONE_NOTE = "No per-task run; the review's full check proves this task.";

/** The non-blank lines of the Evidence section, fenced or not; empty when there is no such section. */
function evidenceText(lines) {
  const { headings } = scan(lines);
  const at = headings.findIndex((heading) => heading.name === 'Evidence');
  if (at < 0) return [];
  const from = headings[at].at + 1;
  const to = at + 1 < headings.length ? headings[at + 1].at : lines.length;
  return lines.slice(from, to).filter((line) => line.trim() !== '');
}

/** The code of a block whose last line is `exit <code>`; null when it has none. */
function exitCode(block) {
  const last = block.body[block.body.length - 1] ?? '';
  const match = last.trim().match(/^exit (\d+)$/);
  return match ? Number(match[1]) : null;
}

const isRed = (block) => {
  const code = exitCode(block);
  return code !== null && code !== 0;
};

/** Lines with the block placed at the end of the Evidence section, or in a new Evidence section at the end. */
function appendBlock(lines, block) {
  const { headings } = scan(lines);
  const at = headings.findIndex((heading) => heading.name === 'Evidence');
  if (at < 0) {
    let last = lines.length - 1;
    while (last > 0 && lines[last].trim() === '') last--;
    return [...lines.slice(0, last + 1), '', '## Evidence', '', ...block, ...lines.slice(last + 1)];
  }
  const start = headings[at].at;
  const stop = at + 1 < headings.length ? headings[at + 1].at : lines.length;
  let cut = stop;
  while (cut > start + 1 && lines[cut - 1].trim() === '') cut--;
  return [...lines.slice(0, cut), '', ...block, ...lines.slice(cut)];
}

export function verifyTask(id, number, red) {
  const found = locate(id, number);
  if (found.error) return fail(found.error);
  const label = `task ${String(number).padStart(2, '0')}`;
  const file = readText(found.path);
  const doc = frontmatter(file.lines);
  if (!doc) return fail(`${label} has no frontmatter`);
  if (!doc.meta.verify) return fail(`${label} has no verify field`);
  if (statusLine(file.lines, doc.end) < 0) return fail(`${label} has no status line`);
  const none = doc.meta.verify === 'none';
  if (none && red) return fail(`${label} has verify none, so it has no red run; nothing written`);
  if (none && doc.meta.test_first === 'true') return fail(`${label} is test_first and cannot have verify none; nothing written`);
  if (none) {
    const marked = file.lines.slice();
    marked[statusLine(file.lines, doc.end)] = 'status: done';
    const lines = appendBlock(marked, [NONE_NOTE]);
    saveText(found.path, { ...file, lines });
    console.log(`loom: ${label} has verify none; no run; status set to done`);
    return 0;
  }
  const blocks = evidenceBlocks(file.lines);
  if (!red && doc.meta.test_first === 'true' && !blocks.some(isRed))
    return fail(`${label} is test_first and has no red run in Evidence; run verify with --red first; nothing written`);

  const run = runVerify(doc.meta.verify);
  if (red) {
    if (run.code === 0) {
      printOutput(run.lines);
      return fail(`${label}: the test did not fail; nothing written`);
    }
    const lines = appendBlock(file.lines, renderBlock(doc.meta.verify, run.lines, run.code));
    printOutput(run.lines);
    saveText(found.path, { ...file, lines });
    console.log(`loom: ${label} recorded a red run (exit ${run.code}); status unchanged`);
    return 0;
  }
  if (run.code !== 0) {
    printOutput(run.lines);
    return fail(`${label}: verify exited ${run.code}; nothing written`);
  }
  const marked = file.lines.slice();
  marked[statusLine(file.lines, doc.end)] = 'status: done';
  const lines = appendBlock(marked, renderBlock(doc.meta.verify, run.lines, 0));
  printOutput(run.lines);
  saveText(found.path, { ...file, lines });
  console.log(`loom: ${label} verified; evidence written and status set to done`);
  return 0;
}

/** Rows of the Proof table whose Proof label is ran, each with the task numbers its Evidence cell names. */
function ranRows(lines) {
  const { headings } = scan(lines);
  const at = headings.findIndex((heading) => heading.name === 'Proof');
  if (at < 0) return [];
  const from = headings[at].at + 1;
  const to = at + 1 < headings.length ? headings[at + 1].at : lines.length;
  const rows = [];
  let inTable = false;
  for (let i = from; i < to; i++) {
    const line = lines[i];
    if (!line.trim().startsWith('|') || !line.trim().endsWith('|')) continue;
    const parts = line.split(/(?<!\\)\|/);
    const cells = parts.slice(1, -1).map((cell) => cell.trim());
    if (!inTable) {
      inTable = cells.join('|') === PROOF_HEADER;
      continue;
    }
    if (cells.every((cell) => /^:?-{3,}:?$/.test(cell))) continue;
    if (cells.length !== 3 || cells[1].replace(/`/g, '').trim() !== 'ran') continue;
    const names = [...cells[2].matchAll(/\btask (\d{2,})\b/g)].map((match) => match[1]);
    if (names.length) rows.push({ at: i, parts, names });
  }
  return rows;
}

export function trimItem(id) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const folder = join('docs', 'work', id);
  const specPath = join(folder, 'spec.md');
  const reportPath = join(folder, 'report.md');
  if (!existsSync(specPath)) return fail(`${specPath} is missing; nothing changed`);
  const spec = frontmatter(readText(specPath).lines);
  if (!spec || spec.meta.status !== 'done') return fail(`${id} is not done; nothing changed`);
  if (!existsSync(reportPath)) return fail(`${id} has no report.md; nothing changed`);

  const report = readText(reportPath);
  const rows = ranRows(report.lines);
  const numbers = [...new Set(rows.flatMap((row) => row.names))];
  const copies = new Map();
  for (const number of numbers) {
    const found = locate(id, Number(number));
    if (found.error) return fail(`${found.error}; nothing changed`);
    const task = readText(found.path);
    const blocks = evidenceBlocks(task.lines);
    // A task with verify none has no block, only the note under Evidence; the note is kept in its place.
    const parts = blocks.length
      ? blocks.map((block) => task.lines.slice(block.start, block.end + 1))
      : [evidenceText(task.lines)].filter((part) => part.length);
    if (!parts.length) return fail(`task ${number} has no Evidence blocks; nothing changed`);
    copies.set(number, parts);
  }

  const evidenceDir = join(folder, 'evidence');
  mkdirSync(evidenceDir, { recursive: true });
  for (const [number, blocks] of copies) {
    const out = [`# Evidence of task ${number}`, ''];
    blocks.forEach((block, index) => {
      if (index) out.push('');
      out.push(...block);
    });
    writeFileSync(join(evidenceDir, `task-${number}.md`), `${out.join('\n')}\n`);
    console.log(`loom: wrote ${join(evidenceDir, `task-${number}.md`)}`);
  }
  for (const row of rows) {
    row.parts[3] = row.parts[3].replace(/\btask (\d{2,})\b/g, (_, number) => `evidence/task-${number}.md`);
    report.lines[row.at] = row.parts.join('|');
  }
  if (rows.length) {
    saveText(reportPath, report);
    console.log(`loom: rewrote ${rows.length} Evidence cell(s) in ${reportPath}`);
  }

  rmSync(join(folder, 'tasks'), { recursive: true, force: true });
  rmSync(join(folder, 'interview.md'), { force: true });
  rmSync(join(folder, 'review.md'), { force: true });
  console.log(`loom: trimmed ${id}; removed tasks/, interview.md and review.md`);
  return 0;
}
