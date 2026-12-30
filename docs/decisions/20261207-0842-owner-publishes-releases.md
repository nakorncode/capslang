---
id: 20261207-0842-owner-publishes-releases
status: in-force
superseded_by: none
created: 2026-12-07T08:42:53+07:00
work_item: 20261207-0842-version-1-0-1
---

# Only the owner creates and pushes release tags

## Decision

Agents do not create or push a version tag and do not publish a release. A published tag is never moved. Pushing commits follows `docs/LOOM.md`.

## Why

A tag publishes a public release. The owner said that tagging and publishing stay with them.

## Consequences

Version work ends with the commands the owner runs to tag and publish.
