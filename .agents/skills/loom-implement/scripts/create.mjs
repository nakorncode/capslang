// The create command: writes a work item's spec, a task file or a decision from its template.
import { existsSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { STAMPED, fail, frontmatter, isoLocal, pad, readText, saveText } from './shared.mjs';

const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const STAMP_AT = /^(\d{4})(\d{2})(\d{2})-(\d{2})(\d{2})$/;
export const CREATE_FORMS = 'create item <slug> [--at YYYYMMDD-HHmm] | create task <work-item-id> <slug> | '
  + 'create decision <slug> [--work <work-item-id>] [--at YYYYMMDD-HHmm]';
// The templates sit beside the spec skill, found from this script's own location.
const TEMPLATES = fileURLToPath(new URL('../../loom-spec/templates/', import.meta.url));

/** The local time given by --at (YYYYMMDD-HHmm), or now; null when --at is not a real date and time. */
function moment(at) {
  if (at === undefined) return new Date();
  const match = at.match(STAMP_AT);
  if (!match) return null;
  const [year, month, day, hour, minute] = match.slice(1).map(Number);
  const date = new Date(year, month - 1, day, hour, minute);
  const same = date.getFullYear() === year && date.getMonth() === month - 1 && date.getDate() === day
    && date.getHours() === hour && date.getMinutes() === minute;
  return same ? date : null;
}

/** The local time as YYYYMMDD-HHmm, the stamp that starts an id. */
const stamp = (date) => `${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}`
  + `-${pad(date.getHours())}${pad(date.getMinutes())}`;

/** Splits `--name value` options from the positional arguments; null when an option is unknown or has no value. */
function options(rest, names) {
  const args = [];
  const found = {};
  for (let at = 0; at < rest.length; at++) {
    const arg = rest[at];
    if (!arg.startsWith('--')) {
      args.push(arg);
      continue;
    }
    const value = rest[at + 1];
    if (!names.includes(arg.slice(2)) || value === undefined || value.startsWith('--')) return null;
    found[arg.slice(2)] = value;
    at++;
  }
  return { args, found };
}

/** Sets the frontmatter fields of a template's lines; an error when a field is missing from the frontmatter. */
function setFields(file, doc, values) {
  const lines = file.lines.slice();
  for (const [key, value] of Object.entries(values)) {
    const at = lines.findIndex((line, index) => index > 0 && index < doc.end && line.match(/^([A-Za-z_]+):/)?.[1] === key);
    if (at < 0) return { error: `a template has no ${key} field in its frontmatter; nothing written` };
    lines[at] = `${key}: ${value}`;
  }
  return { lines };
}

/** Writes a new document from a template with the frontmatter fields set; nothing is written on an error. */
function createFrom(name, target, values) {
  const path = join(TEMPLATES, name);
  if (!existsSync(path)) return fail(`template ${path} is missing; nothing written`);
  const file = readText(path);
  const doc = frontmatter(file.lines);
  if (!doc) return fail(`template ${path} has no frontmatter; nothing written`);
  const set = setFields(file, doc, values);
  if (set.error) return fail(set.error);
  mkdirSync(dirname(target), { recursive: true });
  saveText(target, { ...file, lines: set.lines });
  console.log(`loom: created ${target}`);
  return 0;
}

function createItem(slug, at) {
  if (!SLUG.test(slug)) return fail(`slug must be lowercase letters and numbers joined by single hyphens: ${slug}`);
  const date = moment(at);
  if (!date) return fail(`--at must be a real date and time as YYYYMMDD-HHmm: ${at}`);
  const id = `${stamp(date)}-${slug}`;
  const target = join('docs', 'work', id, 'spec.md');
  if (existsSync(target)) return fail(`${target} already exists; nothing written`);
  return createFrom('spec.md', target, { id, created: isoLocal(date) });
}

function createTask(id, slug) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  if (!SLUG.test(slug)) return fail(`slug must be lowercase letters and numbers joined by single hyphens: ${slug}`);
  const spec = join('docs', 'work', id, 'spec.md');
  if (!existsSync(spec)) return fail(`work item ${id} is missing (${spec}); nothing written`);
  const dir = join('docs', 'work', id, 'tasks');
  const numbers = existsSync(dir)
    ? readdirSync(dir).map((name) => name.match(/^(\d{2})-/)?.[1]).filter(Boolean).map(Number)
    : [];
  const next = pad(Math.max(0, ...numbers) + 1);
  const target = join(dir, `${next}-${slug}.md`);
  if (existsSync(target)) return fail(`${target} already exists; nothing written`);
  return createFrom('task.md', target, { id: next });
}

function createDecision(slug, work, at) {
  if (!SLUG.test(slug)) return fail(`slug must be lowercase letters and numbers joined by single hyphens: ${slug}`);
  const date = moment(at);
  if (!date) return fail(`--at must be a real date and time as YYYYMMDD-HHmm: ${at}`);
  if (work !== undefined) {
    if (!STAMPED.test(work)) return fail(`--work must be a work item id: ${work}`);
    if (!existsSync(join('docs', 'work', work, 'spec.md'))) return fail(`work item ${work} is missing; nothing written`);
  }
  const id = `${stamp(date)}-${slug}`;
  const target = join('docs', 'decisions', `${id}.md`);
  if (existsSync(target)) return fail(`${target} already exists; nothing written`);
  return createFrom('decision.md', target, { id, created: isoLocal(date), work_item: work ?? 'none' });
}

export function create(rest) {
  const [kind, ...tail] = rest;
  if (kind === 'item') {
    const parsed = options(tail, ['at']);
    if (parsed?.args.length === 1) return createItem(parsed.args[0], parsed.found.at);
  } else if (kind === 'task') {
    const parsed = options(tail, []);
    if (parsed?.args.length === 2) return createTask(parsed.args[0], parsed.args[1]);
  } else if (kind === 'decision') {
    const parsed = options(tail, ['work', 'at']);
    if (parsed?.args.length === 1) return createDecision(parsed.args[0], parsed.found.work, parsed.found.at);
  }
  console.error(`usage: loom.mjs ${CREATE_FORMS}`);
  return 1;
}
