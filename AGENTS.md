# capslang

<!-- loom:start v:7 -->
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

- The interview is optional: a work item without one has its open questions settled by the model.
- Documents: `docs/work/<id>/` (`spec.md`, `interview.md`, `tasks/NN-slug.md`, `review.md`,
  `questions.md`), `docs/decisions/`, `docs/research/`, `docs/handoff/`, `docs/ROADMAP.md`,
  `GLOSSARY.md`. `<id>` is `YYYYMMDD-HHmm-<slug>`.
- A closed work item holds `report.md` and an `evidence/` folder. The owner's page `docs/work/INDEX.md`
  lists the work items; regenerate it with `node .loom/validate.mjs index`.
- Create only the files the current task needs, and keep loom's notes inside the work item. Leave
  documents and folders of other tools alone.
- loom checks `docs/work/`, `docs/decisions/`, `docs/research/`, `docs/handoff/` and
  `docs/ROADMAP.md`. A file there that does not follow the layout needs a line in `.loom/allow`, added
  with the user's agreement.
- `status` in frontmatter is the only record of progress. A closed work item keeps its spec, report,
  evidence and questions file; closing deletes its interview, task files and review, and git history
  keeps them.
- After a work item's status changes, refresh the roadmap with `node .loom/validate.mjs roadmap`.
- Check documents with `node .loom/validate.mjs check`.
- Once per clone, enable the commit check: `git config core.hooksPath .loom/hooks`. This replaces the
  hooks in the clone's own hooks folder; when it has some, add `node .loom/validate.mjs check --staged`
  to its pre-commit hook instead.
<!-- loom:end -->
