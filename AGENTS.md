# capslang

<!-- loom:start v:8 -->
## Working with loom

Specs, tasks and decisions live in the repository. Chat in the user's language; write documents in
English.

| To | Use the skill |
|---|---|
| note and order plans (optional) | `loom-roadmap` |
| settle open questions (optional) | `loom-interview` |
| write a spec and its tasks | `loom-spec` |
| work the tasks, writing the spec first when there is none | `loom-implement` |
| review finished work against the standards and the spec, and fix what the spec covers | `loom-review` |
| see which skill to run now, from the state of the repository | `loom-guide` |
| prune finished rows and emptied notes from the roadmap | `loom-prune-roadmap` |
| investigate a question | `loom-research` |
| pass work to another session | `loom-handoff` |
| manage this repository's skills | `loom-equip` |
| run an order unattended, for an owner who leaves: a plain sentence, roadmap row ids or a work item id; marks only unsure choices proposed (none in full mode) | `loom-autopilot` |
| review the proposed decisions an autopilot run left | `loom-review-proposed` |

- Finish mode: commit-branch-merge
- The interview is optional: a work item without one has its open questions settled by the model.
- Documents: `docs/work/<id>/` (`spec.md`, `interview.md`, `tasks/NN-slug.md`, `review.md`,
  `questions.md`), `docs/decisions/`, `docs/research/`, `docs/handoff/`, `docs/ROADMAP.md`,
  `GLOSSARY.md`. `<id>` is `YYYYMMDD-HHmm-<slug>`.
- Create only the files the current task needs, and keep loom's notes inside the work item. Leave
  documents and folders of other tools alone.
- `status` in frontmatter is the only record of progress. A task changes only the paths in its `owns`.
  A closed work item keeps its spec and its report; closing deletes its interview, task files and
  review, and git history keeps them.
- Check a change with the command this file names for the repository; loom runs no script of its own.
<!-- loom:end -->

## Checking a change

Run `cargo test --release` after a change to code or build files.
