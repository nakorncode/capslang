# Smell baseline

Twelve smells to look for in a diff, in a light review and in the Standards reader of a deep one. A smell
is a judgement: a finding about one is `minor`, unless it also breaks a rule that a written file of the
repository states, which makes it a Standards finding of that rule's severity.

1. Duplication: the same logic written twice in the diff, or a copy of logic that already exists nearby.
2. Long unit: a function, test or section that does several jobs and would read better split.
3. Deep nesting: more than three levels of conditions or loops, where early returns would flatten it.
4. Dead code: a branch, parameter, file or comment that nothing reaches.
5. Unclear name: a name that says how or what type instead of why, or two names for one thing.
6. Magic value: a bare number or string whose meaning is only in the author's head.
7. Restating comment: a comment that repeats the line below it instead of saying why.
8. Shotgun change: one idea that had to be edited in many places, so the next change will miss one.
9. Leaky seam: a module that reaches into another's internals, or a test that pins how instead of what.
10. Speculative generality: an option, hook or layer that nothing in the diff uses.
11. Unhandled edge: input at a boundary, such as empty, missing or oversized, that the diff does not meet.
12. Odd one out: a new pattern where the surrounding files already use another for the same job.
