# Long runs per harness

This file says how to keep one `loom-autopilot` run going, how to bound it and how to resume it, in
Claude Code, Codex, OpenCode and Kiro. The goal line of `../SKILL.md` section 0 is the condition used
for the bound.

None of the points below was tried in the repository where this file was written. Every point is marked
`untried`. Each point is also marked `documented` when the harness documentation states it, or
`unverified` when no documentation states it. Try an `unverified` point before relying on it.

No setting below skips every permission check. Do not use a setting that does so, except inside a
container, a virtual machine or a sandbox runtime.

## Claude Code

- Keep going: type the goal line of `../SKILL.md` section 0 as `/goal`. A separate model judges the
  condition met or impossible. `/goal` also works with `claude -p`. Documented; untried.
- Permission: for an unattended run use `--permission-mode auto`, or `dontAsk` with an allow list.
  `--permission-prompts none` needs Claude Code 2.1.259 or later. Documented; untried.
- `--dangerously-skip-permissions` is documented only for a container, a virtual machine or a sandbox
  runtime. Documented; untried.
- Bound: the `stop after <N> turns` part of the goal line. Whether the goal judge keeps to it is
  unverified; try it with a small number.
- Resume: a goal comes back on resume. A rate or usage limit pauses it, and an interactive session
  resumes when the limit resets. Documented; untried.
- Unverified: whether a skill can set the goal or the permission mode itself. Try it first.

## Codex

- Keep going: `/goal` in the interactive CLI, from version 0.128.0, with pause, resume, clear and a
  budget-limited state. Documented; untried. Whether `codex exec` accepts a goal is unverified; try it.
- Headless: `codex exec`. Documented; untried.
- Permission: `codex exec --sandbox workspace-write`, with approvals set to `never`. Documented; untried.
- Important: under the `workspace-write` sandbox, `.git` and the Git directory of a worktree are
  read-only. So commits cannot run unattended with approvals off, because loom commits in the work
  branch. Documented; untried.
- Unverified: whether `--approve-for-me` lets commits through unattended. Run one commit with it first.
- Bound: the documented bound is the budget-limited state of `/goal`. Whether the turn count of the goal
  line binds a Codex goal is unverified.
- Resume: `codex exec resume --last` continues a run. `/goal` can also resume. Documented; untried.
- Unverified: the rate limit behaviour of headless Codex.

## OpenCode

- Keep going: `opencode run`, headless. No goal or loop feature was found. A plugin receives a
  `session.idle` event; using it to keep a run going is unverified. Documented; untried.
- Permission: `--auto` approves whatever is not explicitly denied. Set the denies first. Documented;
  untried.
- Bound: no bound feature was found, so nothing reads the turn count of the goal line. An outer
  script that calls `opencode run` is the fallback. Untried.
- Resume: `opencode run --continue`, or `--session` with a session id. Documented; untried.
- Unverified: the rate limit behaviour of headless OpenCode.

## Kiro

- Keep going: `chat --no-interactive` of the Kiro CLI. No goal mode was found, so the goal line has no
  reader. Documented; untried.
- Permission: `--trust-tools` with a list of tools. Prefer the list. `--trust-all-tools` is broad; do not
  use it outside a container or a virtual machine. Documented; untried.
- Bound: the headless workflow timeout. Documented; untried.
- Resume: headless runs can be resumed. The exact command is not recorded here; read the Kiro headless
  page before use. Documented; untried.

## Whatever the harness

A run keeps its state in files: the roadmap, the work item folders and the work branches. A resumed run
reads them again, as section 9 of `../SKILL.md` says, so it does not depend on the harness remembering the
conversation.
