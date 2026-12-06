---
name: loom-interview
description: Interview the user in rounds until every open decision is settled, and record the interview in a work item. Use when the user wants to shape, plan or stress-test a feature or change before a spec.
license: MIT
metadata:
  internal: true
---

# loom-interview

Interview the user relentlessly until you reach a shared understanding. Map it as a **design tree**:
every decision branches into the decisions that hang off it.

The interview is optional. A work item without one has its open choices settled by the model, as
`../loom-spec/SKILL.md` describes. An owner who wants to settle them runs this skill.

Adapted from mattpocock/skills (MIT).

## Record

The interview lives in `docs/work/<id>/interview.md`, `<id>` being `YYYYMMDD-HHmm-<slug>` from the
current time. Continue the existing folder when the topic already has one; otherwise create it from
`templates/interview.md` (beside this file). Update it after every round. When `docs/ROADMAP.md` has a row for this topic, put the work item id
in its Work column and run `node .loom/validate.mjs roadmap`. Write it in English,
recording each answer faithfully and translating it when the chat is in another language.

## Glossary

`GLOSSARY.md` at the repository root names the terms of the project. Read it, when it exists, before
the first round, and keep it during the whole interview:

- When the user uses a term against its meaning there, say so at once and ask which meaning holds.
- When a word is vague or stands for two things, propose one term for each and ask it in the round.
- Test how two terms relate with a concrete case, such as one that sits on the boundary between them.
- When the user says how something works, check it against the code and name any contradiction.
- Write a term into the file as soon as it is settled, not at the end: one line per term, in
  alphabetical order, as `- **term**: what it means.`, naming the words to avoid for it when there are
  some. Create the file under a `# Glossary` heading with the first term.

The file holds terms only: no implementation detail, decisions or plans. Add a word only when it has a
meaning in this project that a newcomer could get wrong.

## Rounds

Work the tree in **rounds**. The **frontier** is every decision whose prerequisites are already
settled. Ask the whole frontier in one round, then wait for the answers. A question that depends on
another question still open belongs to a later round.

Write each round in the user's chat language, as plain chat text.

### Facts first

Finding facts is your job. Before asking, check every fact a question depends on with the tools you
have, and meanwhile ask what does not depend on it. Mark each fact `verified` (checked in this session,
with path and line, command or URL) or `unverified` (name what would settle it). Decisions belong to
the user.

When a question rests on facts you do not reliably know, such as how an outside tool behaves today or
how the options compare, run `../loom-research/SKILL.md` for it without being asked, and link the
record in the Source column of the facts table.

Use a sub-agent for anything larger than a quick lookup. Pick it in this order: first an agent profile
or role that the user or the repository has configured in the harness and that fits the work (the
configured profile comes first); otherwise a general sub-agent with its role stated in the prompt. Do a
lookup small enough to finish directly without one.

### Round format

Number questions `Q1`, `Q2`, one scheme per session. Each question:

```
❓ **Q1** - **<title, phrased so that "yes" accepts your recommendation>**

<One paragraph of 2-4 sentences: what this decides, why now, the evidence inline with anything
unconfirmed marked unverified, ending with "choose whether to X or Y".>

- **A:** <the option>
  - Purpose: <what it achieves>
  - Pros: <...>
  - Cons / risk: <...>
- **B:** <the option>
  - Purpose: <...>
  - Pros: <...>
  - Cons / risk: <...>
- **C:** <the option>
  - Purpose: <...>
  - Pros: <...>
  - Cons / risk: <...>

➡️ **Recommend: A** - <why this over the others: the fact it rests on, and what it gives up, in one or
two lines>

---
```

- Offer at least three options, and five or more when the question has them. Letter them `A`, `B`,
  `C` and on, with no upper limit.
- Every option carries its own Purpose, Pros and Cons / risk lines in that shape; never shorten a later
  option to one line. Keep each line short.
- Every option is one somebody could reasonably choose, and differs from the others. When fewer than
  three such options exist, say why under them instead of adding a filler.
- A question that holds two separate choices is two questions.
- Every question carries a recommendation, and never a bare letter: say why it fits the facts of this
  repository and what it gives up against the nearest alternative. Name several letters when a
  combination is best, and say why those letters belong together.
- Each question must be answerable cold, by someone who reads only that paragraph and its options.
- Accept loose answers: `A`, `Q1=B`, `A + C`, `all recommended`, or prose. Act on the intent.
- From round two, open with one line per settled decision, then a legend naming every code the round
  still uses (more than about eight codes means two rounds).
- A settled decision stays settled until the user or new evidence reopens it; cite the evidence.

## Finish

The interview is done when the frontier is empty. Post one summary in the chat language:

- **Decisions:** each question with the chosen letter and its words.
- **Plan:** the ordered steps.
- **Out of scope / open items.**
- **Risk and undo:** what can be reverted and what cannot.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Add the work item id when there is one. Start none of them yourself.

After the summary recommend `loom-implement <id>`, which writes the spec and does the work.
The alternatives are `loom-spec <id>` for the spec only and, when the work belongs in a fresh
session, `loom-handoff`. A reply that corrects or adds an answer updates the record and the summary,
then recommends again.
