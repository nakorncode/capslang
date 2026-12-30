---
id: 20261230-2000-releases-on-owner-order
status: in-force
superseded_by: none
created: 2026-12-30T20:00:00+07:00
work_item: 20261230-1716-language-indicator
---

# Release tags are created only when the owner orders that release

## Decision

An agent creates and pushes a version tag, which publishes a release, only when the owner asks for that release in the current conversation and the version number is settled with them. A published tag is never moved. Pushing commits follows `docs/LOOM.md`.

## Why

A tag publishes a public release. The owner kept that step to themselves at first, and on 2026-12-30 asked an agent to release 1.1.0.

## Consequences

Version work that was not ordered as a release ends with the commands the owner runs to tag and publish.
