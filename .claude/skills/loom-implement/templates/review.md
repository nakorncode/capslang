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

| Acceptance | Proof | How |
|---|---|---|
| <each acceptance item, as written in the spec> | <ran, read or person> | <what was run or read, or what a person must do> |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | <what is wrong, where> | <blocking | minor> | <fixed in commit hash; fixed, uncommitted; fix task NN; proposal; open; or accepted debt> |

## Accepted debt

- <what was left on purpose and why, or "none">
