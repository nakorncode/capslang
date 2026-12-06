---
work_item: <work item id>
created: <ISO 8601 with offset, the time the work item closed>
---

# Report: <work item title, in plain words>

## Result

<Plain words for an owner who does not read the code: what can be done now that could not be done
before, in two to five sentences. Say what is not done yet.>

## Try it

<Numbered steps the owner can follow without reading the code. Give the exact command to run or the
page to open, and what the owner should see.>

1. <first step>
2. <second step>

## Proof

<Copied from review.md, one row per acceptance item. The label says how far to trust the item: ran
means a run showed it, read means it was checked by reading only, person means a person still has to
check it.>

| Acceptance | Proof | Evidence |
|---|---|---|
| <acceptance item, as written in the spec> | <ran, read or person> | <for ran: evidence/<file> or task NN; for read or person: how it was checked, or what a person must do> |

## Unsure choices

<Each decision with a source starting with proposed, and each other choice that was less than 75
percent sure.
For each one: the choice in plain words, and what it costs if it is wrong. Or write None.>

## Undo

<How to take this work back: the commit or commits to revert, or the steps to undo it.>

## Needs you

<Every row labelled person, and every command the owner has to run, such as a push or a pull request.
Or write None.>

## Lessons

<Two lines. What slowed the work, and what should change in the skills, the checks or the repository
rules. Or write None.>
