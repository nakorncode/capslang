#!/usr/bin/env node
// Helpers for loom-equip.
//   equip.mjs inspect <source> <skill>   download into a scratch folder and report what it would run
//   equip.mjs shadows <name>             list personal skills with the same name
//   equip.mjs sync <name>                copy .agents/skills/<name> over each configured harness folder
//   equip.mjs check                      check the frontmatter and harness copies of repository skills
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

// Commands run inside repositories: Windows must not take a program from the current folder.
process.env.NoDefaultCurrentDirectoryInExePath = '1';

const PERSONAL = ['.claude/skills', '.agents/skills', '.codex/skills', '.config/opencode/skills', '.kiro/skills'];
// Harness name in .loom/config.json, and the project folder that holds its copy of a repository skill.
const HARNESS_FOLDERS = { 'claude-code': '.claude/skills', kiro: '.kiro/skills' };
const SCRIPT = /\.(sh|bash|zsh|fish|ps1|psm1|bat|cmd|js|mjs|cjs|ts|py|rb|pl|php|exe|dll|so|wasm)$/i;
const NAME = /^[a-z0-9]+(-[a-z0-9]+)*$/;

function fail(message) {
  console.error(`loom-equip: ${message}`);
  process.exit(1);
}

const list = (dir, prefix = '') => readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
  entry.isDirectory() ? list(join(dir, entry.name), `${prefix}${entry.name}/`) : [`${prefix}${entry.name}`]);

const unix = (text) => text.replace(/^﻿/, '').replace(/\r\n/g, '\n');
const frontmatter = (text) => unix(text).match(/^---[ \t]*\n([\s\S]*?)\n---[ \t]*(\n|$)/)?.[1];

/** Repository commands act on the repository root, wherever they are called from. */
function atRoot() {
  const out = spawnSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' });
  if (out.status !== 0) fail('run this inside a git repository');
  process.chdir(out.stdout.trim());
}

function inspect(source, skill) {
  if (!source || !NAME.test(skill ?? '')) fail('usage: inspect <source> <skill>');
  if (/["\r\n%]/.test(source)) fail('the source holds characters a source cannot have');
  const local = existsSync(source) ? resolve(source) : source.replace(/(?<=[^\\/:])[\\/]+$/, '');
  const scratch = mkdtempSync(join(tmpdir(), 'loom-inspect-'));
  spawnSync('git', ['init', '-q'], { cwd: scratch });
  const args = ['--yes', 'skills@1.10.0', 'add', local, '--skill', skill, '-a', 'codex', '--copy', '-y'];
  const windows = process.platform === 'win32';
  const options = { cwd: scratch, encoding: 'utf8', env: { ...process.env, DO_NOT_TRACK: '1' } };
  // npx is a batch file on Windows, so it needs a shell; the arguments are validated above and quoted.
  const out = windows
    ? spawnSync(['npx', ...args.map((a) => `"${a}"`)].join(' '), { ...options, shell: true })
    : spawnSync('npx', args, options);
  const folder = join(scratch, '.agents/skills', skill);
  if (out.status !== 0 || !existsSync(join(folder, 'SKILL.md'))) fail(`download failed\n${out.stdout}${out.stderr}`);
  const files = list(folder).sort();
  const main = unix(readFileSync(join(folder, 'SKILL.md'), 'utf8'));
  const front = frontmatter(main);
  // Without it the requested permissions cannot be shown, so there is nothing safe to approve.
  if (front === undefined) fail(`no frontmatter could be read; read the file yourself: ${join(folder, 'SKILL.md')}`);
  const scripts = files.filter((f) => SCRIPT.test(f) || f.startsWith('scripts/')
    || readFileSync(join(folder, f)).subarray(0, 2).toString() === '#!');
  const onLoad = main.split('\n').filter((line) => /(^|\s)!`[^`]+`/.test(line) || /^```!/.test(line));
  const hash = JSON.parse(readFileSync(join(scratch, 'skills-lock.json'), 'utf8')).skills[skill]?.computedHash;
  const section = (title, items) => console.log(`\n${title}:\n${items.length ? items.map((i) => `  ${i}`).join('\n') : '  none'}`);
  console.log(`skill: ${skill}\ncopy to read: ${folder}\nhash: ${hash}`);
  section('frontmatter, including requested permissions', front.split('\n'));
  section('scripts', scripts);
  section('commands run when the skill loads', onLoad);
  section('all files', files);
}

function shadows(name) {
  if (!NAME.test(name ?? '')) fail('usage: shadows <name>');
  const found = PERSONAL.map((p) => join(homedir(), p, name)).filter((p) => existsSync(p));
  console.log(found.length ? found.map((p) => `shadow: ${p}`).join('\n') : `no personal skill named ${name}`);
  if (found.length) process.exitCode = 1;
}

const harnesses = () => existsSync('.loom/config.json')
  ? JSON.parse(readFileSync('.loom/config.json', 'utf8')).harnesses ?? []
  : [];

/** Project folders that hold a copy of each repository skill, for the configured harnesses. */
const copyFolders = () => Object.entries(HARNESS_FOLDERS)
  .filter(([harness]) => harnesses().includes(harness))
  .map(([harness, folder]) => ({ harness, folder }));

/** Compares relative file lists and bytes; CRLF counts as LF and metadata.json is left out. */
function differs(from, to) {
  const files = (dir) => list(dir).filter((f) => f.split('/').pop() !== 'metadata.json').sort();
  // latin1 maps each byte to one character, so no byte sequence is lost or merged, unlike UTF-8 decoding.
  const bytes = (path) => readFileSync(path).toString('latin1').replace(/\r\n/g, '\n');
  const a = files(from);
  const b = files(to);
  if (a.length !== b.length || a.some((f, i) => f !== b[i])) return true;
  return a.some((f) => bytes(join(from, f)) !== bytes(join(to, f)));
}

function sync(name) {
  atRoot();
  const from = join('.agents/skills', name ?? '');
  if (!NAME.test(name ?? '') || !existsSync(from)) fail('usage: sync <name of a skill in .agents/skills>');
  const targets = copyFolders();
  if (!targets.length) return console.log('Claude Code and Kiro are not configured; nothing to copy');
  for (const { folder } of targets) {
    const to = join(folder, name);
    rmSync(to, { recursive: true, force: true });
    cpSync(from, to, { recursive: true });
    console.log(`copied ${from} to ${to}`);
  }
}

function check() {
  atRoot();
  const base = '.agents/skills';
  const problems = [];
  for (const name of existsSync(base) ? readdirSync(base).sort() : []) {
    const path = join(base, name, 'SKILL.md');
    const front = existsSync(path) ? frontmatter(readFileSync(path, 'utf8')) : undefined;
    if (!front) { problems.push(`${name}: SKILL.md with frontmatter is missing`); continue; }
    const value = (key) => front.match(new RegExp(`^${key}:[ \\t]*(.*)$`, 'm'))?.[1].replace(/^(["'])(.*)\1$/, '$2');
    if (value('name') !== name || !NAME.test(name) || name.length > 64) problems.push(`${name}: name must equal the folder, lowercase with hyphens`);
    const description = value('description') ?? '';
    if (!description || description.length > 1024) problems.push(`${name}: description must be one line of 1 to 1024 characters`);
    for (const { harness, folder } of copyFolders()) {
      const copy = join(folder, name);
      if (harness === 'claude-code' && !existsSync(join(copy, 'SKILL.md'))) problems.push(`${name}: no copy for Claude Code`);
      if (harness !== 'kiro') continue;
      if (!existsSync(join(copy, 'SKILL.md'))) problems.push(`${name}: no copy for Kiro in ${folder}; fix it with equip.mjs sync ${name}`);
      else if (differs(join(base, name), copy)) problems.push(`${name}: copy for Kiro in ${folder} differs from ${join(base, name)}; fix it with equip.mjs sync ${name}`);
    }
    for (const home of PERSONAL)
      if (existsSync(join(homedir(), home, name))) console.log(`warning: ${name} is also in ~/${home}`);
  }
  console.log(problems.length ? problems.join('\n') : 'skills ok');
  if (problems.length) process.exitCode = 1;
}

const [command, ...args] = process.argv.slice(2);
const commands = { inspect, shadows, sync, check };
if (!commands[command]) fail(`unknown command; use ${Object.keys(commands).join(', ')}`);
commands[command](...args);
