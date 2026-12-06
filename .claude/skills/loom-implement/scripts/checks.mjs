// The checks command: runs the typecheck and suite commands of .loom/config.json and writes their evidence.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { STAMPED, fail, printOutput, renderBlock, runVerify } from './shared.mjs';

// The check keys of .loom/config.json, in the order they run; an evidence file is at most 1 MB, as validate.mjs requires.
const CHECK_KEYS = ['typecheck', 'suite'];
const EVIDENCE_LIMIT = 1048576;

/** The check commands set in .loom/config.json, in run order; an error when the file or a set key is not usable. */
function checkCommands() {
  const path = join('.loom', 'config.json');
  if (!existsSync(path)) return { commands: [] };
  let saved;
  try {
    saved = JSON.parse(readFileSync(path, 'utf8'));
  } catch (error) {
    return { error: `${path} cannot be read: ${error.message}` };
  }
  const commands = [];
  for (const name of CHECK_KEYS) {
    if (saved?.[name] === undefined || saved[name] === null) continue;
    if (typeof saved[name] !== 'string' || !saved[name].trim()) return { error: `${name} in ${path} must be a non-empty string` };
    commands.push({ name, command: saved[name] });
  }
  return { commands };
}

/** Runs the set check commands in the current directory and writes their evidence files, once all of them pass. */
export function checksItem(id) {
  if (!STAMPED.test(id)) return fail(`work item id must be YYYYMMDD-HHmm-slug: ${id}`);
  const config = checkCommands();
  if (config.error) return fail(`${config.error}; nothing run`);
  if (!config.commands.length) {
    console.log('loom: no typecheck or suite command is configured');
    return 0;
  }
  const folder = join('docs', 'work', id);
  if (!existsSync(folder)) return fail(`${folder} is not found; nothing run`);

  // Each run stops the list at its first failure, so a failed run writes no file for any command.
  const texts = [];
  for (const { name, command } of config.commands) {
    const run = runVerify(command);
    printOutput(run.lines);
    if (run.code !== 0) return fail(`${name}: ${command} exited ${run.code}; nothing written`);
    texts.push({ name, text: `${[`# Evidence of ${name}`, '', ...renderBlock(command, run.lines, 0)].join('\n')}\n` });
  }
  const large = texts.find(({ text }) => Buffer.byteLength(text) > EVIDENCE_LIMIT);
  if (large) return fail(`${large.name} evidence would be over 1 MB; nothing written`);

  const dir = join(folder, 'evidence');
  mkdirSync(dir, { recursive: true });
  for (const { name, text } of texts) {
    const path = join(dir, `${name}.md`);
    writeFileSync(path, text);
    console.log(`loom: wrote ${path}`);
  }
  console.log(`loom: checks passed: ${texts.map(({ name }) => name).join(', ')}`);
  return 0;
}
