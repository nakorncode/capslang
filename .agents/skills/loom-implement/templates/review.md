---
work_item: <work item id>
created: <ISO 8601 with offset>
base: <commit the reviewed diff starts from>
verdict: <pass | changes-required>
---

# Review: <work item title>

## Checked

- Depth: <light or deep, and why>
- Spec: <each acceptance item and how it was checked>
- Standards: <the repository rules applied to the diff>

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| <each acceptance item, as written in the spec> | <ran, read or person> | <for ran: evidence/<file> or task NN; for read or person: how it was checked, or what a person must do> |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | <what is wrong, where> | <blocking | minor> | <fixed in commit hash; fixed, uncommitted; fix task NN; proposal; open; or accepted debt> |

## Accepted debt

- <what was left on purpose and why, or "none">
