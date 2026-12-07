---
name: loom-roadmap
description: Keep an optional roadmap, a notebook of what the repository may do next, and recommend how to start one item. Use when the user wants to note, order, reject or remove plans, see what is done or not started, or pick the next one.
license: MIT
metadata:
  internal: true
---

# loom-roadmap

The roadmap is optional: a notebook of what the repository may do, kept in `docs/ROADMAP.md`. No
work needs it, and a plan in it is no promise. Create it from `templates/roadmap.md` beside this file
when the user wants one. Chat in the user's language; the roadmap is English.

## Shape

- Each `## <phase>` heading has one table: `ID | Item | Work | Status`. Phase names are free, and row
  order is plan order.
- An id is `R<number>`, one higher than the number in the `Highest id used` line under the title;
  update that line with every new row, and add it when it is missing. Ids are never reused or renumbered, so an inserted row keeps
  its new number wherever it sits.
- `Work` is the work item id, or `none` (not started), `deferred` or `dropped`.
- `Status` follows `Work`, and you write it by hand whenever you change `Work` or find that a work
  item's spec changed: `none` is `not started`, `deferred` and `dropped` are themselves; a work item id
  is `interviewing` when its folder has no `spec.md`, otherwise `specified` for a spec with
  `status: open`, `in progress` for `active`, `done` for `done` and `dropped` for `dropped`. In a new row
  write `not started`.
- `## Notes` at the end holds an optional short `### R<n>` section per item. Detail belongs in the
  item's interview.
- `loom-autopilot` adds a row for a plain-sentence order under `## Orders`, the section before
  `## Not doing`.

## Change

Add, insert, reorder, move between phases or edit rows as asked. When the user pours out many ideas,
propose phases and an order, mark your proposal as such, and ask before writing it.

- **Not doing:** move the row to the table under `## Not doing`, adding that phase before Notes when
  it is missing, set `Work` to `dropped`, and ask why;
  write the reason in its note. To take it up again, move it back and set `Work` to `none`.
- **Delete:** only when the user asks, and only a row with no work item, such as a duplicate or a
  mistake. Remove its note too and leave the `Highest id used` line as it is.
- **With a work item:** the row stays. It is dropped or finished through that work item's `status`;
  once dropped it may move to `## Not doing`, keeping its work item id.

## Show

Answer what is done, in progress and not started from the table, after checking each row's Status
against its work item's spec and correcting it by hand.

## Next

Run with no item named. Recommend and change nothing: no folder, no row and no status is written.

1. Take the first row from the top whose Work is a work item that is open or active. A work item counts
   as open or active when its folder has no `spec.md` (interviewing), or its spec has `status: open` or
   `status: active`. Rows whose work item is done or dropped, and deferred or dropped rows, are skipped.
2. If one is found, read its note first. When it holds a `Set aside:` line, the row waits on its work
   branch even though its work item is open or active: name the row and recommend `loom-autopilot <Rn>`,
   which continues it. Otherwise name the row and the command for its stage: interviewing recommends
   `loom-interview <id>`; specified or in progress recommends `loom-implement <id>`.
3. Otherwise, a row whose note holds a `Set aside:` line waits on its work branch. Name the row and
   recommend `loom-autopilot <Rn>`, which continues it.
4. Otherwise take the first row whose Work is `none`. Recommend starting it with `loom-roadmap <Rn>`,
   and say the user runs it.
5. Otherwise say that nothing is ready, list the rows whose Work is `deferred`, and offer to add a row.
   Ask before writing anything.

## Start one

1. Take the item only when the user names it. Without a name, the Next section applies instead.
2. Say which item it is. When it is too large for one work item, propose splitting it into rows first.
3. Write no work item folder and no interview file, change no `Work` cell, and do not run
   `loom-interview`. Recommend only these commands:
   - an item with open choices that only the owner can settle: `loom-interview <Rn>` first, and
     `loom-autopilot <Rn>` as the alternative;
   - a small or clear item: `loom-autopilot <Rn>` first, and `loom-interview <Rn>` as the alternative;
   - a row whose note holds a `Set aside:` line waits on its work branch: recommend `loom-autopilot <Rn>`
     to continue it.

## After any change

Check the Status of each row you touched, show what changed, and ask whether to commit.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

Recommend `loom-roadmap` followed by the id of the next item to start, for example `loom-roadmap R2`.
When the user named an item, recommend the commands of Start one instead. A row whose note holds a
`Set aside:` line is named with `loom-autopilot <Rn>`.
