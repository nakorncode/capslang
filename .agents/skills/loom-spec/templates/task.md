---
id: <NN, equal to the file name prefix>
status: open
blocked_by: []
owns: [<path or folder this task may change>]
verify: <one command that proves the task is done, or none>
test_first: false
---

# <Task title: a narrow, complete slice of the work>

## Goal

<What is true when this task is done.>

## Acceptance

- [ ] <checkable statement>

## Notes

<Paths, interfaces and constraints the implementer needs.>

## Evidence

<Empty until the task closes. A `none` task gets one plain note line from the script. Otherwise one fenced block: the line `$ <verify command>`, its real output,
and the line `exit 0`.>
