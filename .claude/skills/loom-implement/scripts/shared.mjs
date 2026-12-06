// Shared helpers of the action script: text files, frontmatter and evidence blocks, the shell, Git and validator helpers, and the stop and fail messages.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, sep } from 'node:path';

export const STAMPED = /^\d{8}-\d{4}-[a-z0-9]+(-[a-z0-9]+)*$/;
export const TASK_FILE = /^(\d{2,})-[a-z0-9]+(-[a-z0-9]+)*\.md$/;
const KEEP_LINES = 200;

const BOM = '﻿';
export const PROOF_HEADER = 'Acceptance|Proof|Evidence';

export const fail = (message) => {
  console.error(`loom: ${message}`);
  return 1;
};

/** Text split into lines, with its byte order mark and line ending kept for writing back. */
export function readText(path) {
  const raw = readFileSync(path, 'utf8');
  const bom = raw.startsWith(BOM) ? BOM : '';
  return { bom, eol: raw.includes('\r\n') ? '\r\n' : '\n', lines: raw.slice(bom.length).split(/\r?\n/) };
}

export function saveText(path, { bom, eol, lines }) {
  writeFileSync(path, bom + lines.join(eol));
}

export const unquote = (value) => value.replace(/^(["'])(.*)\1$/, '$2');

/** Frontmatter: the index of its closing fence and the `key: value` pairs between the fences. */
export function frontmatter(lines) {
  if (lines[0] !== '---') return null;
  const end = lines.indexOf('---', 1);
  if (end < 0) return null;
  const meta = {};
  for (const line of lines.slice(1, end)) {
    const pair = line.match(/^([A-Za-z_]+):\s*(.*)$/);
    if (pair && !(pair[1] in meta)) meta[pair[1]] = unquote(pair[2].trim());
  }
  return { end, meta };
}

/** Fenced blocks and level-two headings of a file; each block is tagged with the section it sits in. */
export function scan(lines) {
  const blocks = [];
  const headings = [];
  let fence = null;
  let section = null;
  let block = null;
  lines.forEach((line, at) => {
    const mark = line.match(/^\s*(`{3,}|~{3,})/)?.[1] ?? null;
    if (fence) {
      if (mark && mark.startsWith(fence)) {
        block.end = at;
        blocks.push(block);
        fence = null;
      } else block.body.push(line);
    } else if (mark) {
      fence = mark;
      block = { section, start: at, end: at, body: [] };
    } else if (line.startsWith('## ')) {
      section = line.slice(3).trim();
      headings.push({ name: section, at });
    }
  });
  return { blocks, headings };
}

/** The fenced block of one run: the command line, the output lines and the exit line. */
export function renderBlock(command, output, code) {
  const runs = output.map((line) => line.match(/^\s*(`{3,})/)?.[1].length ?? 0);
  const fence = '`'.repeat(Math.max(3, Math.max(0, ...runs) + 1));
  return [`${fence}text`, `$ ${command}`, ...output, `exit ${code}`, fence];
}

/** Index of the frontmatter status line; -1 when there is none. */
export function statusLine(lines, end) {
  return lines.findIndex((line, at) => at > 0 && at < end && /^status:/.test(line));
}

/** Runs a command through the shell in `dir`; returns its last output lines and its exit code. */
export function runVerify(command, dir = process.cwd()) {
  const result = spawnSync(command, { shell: true, cwd: dir, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (result.error) return { lines: [result.error.message], code: 1 };
  const text = [result.stdout, result.stderr]
    .filter(Boolean)
    .map((part) => (part.endsWith('\n') ? part : `${part}\n`))
    .join('');
  const lines = text.split(/\r?\n/);
  if (lines[lines.length - 1] === '') lines.pop();
  return { lines: lines.slice(-KEEP_LINES), code: result.status ?? 1 };
}

export const printOutput = (lines) => {
  for (const line of lines) console.log(line);
};

/** The one task file of a work item whose number matches, under `base`; an error message otherwise. */
export function locate(id, number, base = '.') {
  if (!STAMPED.test(id)) return { error: `work item id must be YYYYMMDD-HHmm-slug: ${id}` };
  const dir = join(base, 'docs', 'work', id, 'tasks');
  const found = existsSync(dir)
    ? readdirSync(dir).filter((name) => {
      const match = name.match(TASK_FILE);
      return match && Number(match[1]) === number;
    })
    : [];
  if (found.length !== 1) return { error: `task ${number} of ${id} is not found once in ${dir}` };
  return { path: join(dir, found[0]) };
}

export const pad = (value, width = 2) => String(value).padStart(width, '0');

/** The local time as ISO 8601 with offset, for example 2026-12-06T13:33:00+07:00. */
export function isoLocal(date) {
  const offset = -date.getTimezoneOffset();
  const abs = Math.abs(offset);
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
    + `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`
    + `${offset < 0 ? '-' : '+'}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
}

/** The cells of a table row, without the outer pipes. */
export const cellsOf = (line) => line.trim().split(/(?<!\\)\|/).slice(1, -1).map((cell) => cell.trim());
export const isTableRow = (line) => line.trim().startsWith('|') && line.trim().endsWith('|');
export const gitPath = (path) => path.split(sep).join('/');

/** The decision rows of spec.md whose Source starts with proposed, as their number and text. */
export function proposedDecisions(lines) {
  return lines.filter(isTableRow)
    .map(cellsOf)
    .filter((cells) => cells.length === 4 && /^D\d+$/.test(cells[0]) && cells[3].startsWith('proposed'))
    .map((cells) => ({ number: cells[0], text: cells[1] }));
}

/** Runs git with an argument list in `dir`, the current directory by default; returns its exit code and its output. */
export function gitRun(args, dir = process.cwd()) {
  // GIT_EDITOR=true keeps a rebase that continues from waiting for an editor.
  const result = spawnSync('git', args, { cwd: dir, encoding: 'utf8', env: { ...process.env, GIT_EDITOR: 'true' } });
  const stdout = result.stdout ?? '';
  const text = `${stdout}${result.stderr ?? ''}`;
  return { code: result.status ?? 1, stdout, text };
}

/** Runs .loom/validate.mjs with its arguments in `dir`; returns its exit code and its output. */
export function validatorIn(dir, ...args) {
  const result = spawnSync(process.execPath, [join('.loom', 'validate.mjs'), ...args], {
    cwd: dir,
    encoding: 'utf8',
  });
  return { code: result.status ?? 1, text: `${result.stdout ?? ''}${result.stderr ?? ''}` };
}

/** Runs .loom/validate.mjs with its arguments in the current directory; returns its exit code and its output. */
export const validator = (...args) => validatorIn(process.cwd(), ...args);

export const echo = (text) => {
  if (text.trim()) console.log(text.trimEnd());
};

/** Commits the paths with the message; `all` also stages their deletions. Returns 0, or 1 after git's output. */
export function commitPaths(paths, message, all = false, dir = process.cwd()) {
  const added = gitRun(['add', ...(all ? ['-A'] : []), '--', ...paths], dir);
  if (added.code !== 0) return fail(`git add failed; nothing committed: ${added.text.trim()}`);
  const committed = gitRun(['commit', '-m', message], dir);
  if (committed.code !== 0) return fail(`git commit "${message}" failed: ${committed.text.trim()}`);
  console.log(`loom: committed ${message}`);
  return 0;
}

export const refOf = (name) => `refs/heads/${name}`;
export const stop = (message) => {
  console.error(`loom: ${message}`);
  return 2;
};
