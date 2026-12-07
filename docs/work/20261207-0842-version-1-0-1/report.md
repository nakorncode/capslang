---
work_item: 20261207-0842-version-1-0-1
created: 2026-12-07T08:44:06+07:00
---

# Report: Version 1.0.1 for the transparent icon fix

## Result

The package version is now 1.0.1, so a tag named v1.0.1 will pass the release workflow check. The built program carries file version 1.0.1. Nothing was pushed or tagged. The v1.0.0 tag and its release stay as they are, so the old release page keeps the white icon until the new one is published.

## Try it

1. Run the commands under Needs you, one at a time.
2. Open the Actions page and wait for the build and release runs to finish.
3. Open the Releases page and check that 1.0.1 has the installer attached.
4. Install it and check that the icon has no white square.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Cargo.toml and Cargo.lock show version 1.0.1; build and tests pass | ran | evidence/task-01.md (build); `cargo test` 19 passed, `cargo build --release` finished in this review |
| The built executable carries file version 1.0.1 | ran | evidence/file-version.txt |
| The report lists the owner's push and tag commands and the checks after | person | The report is written when the item closes; the owner must confirm it lists the commands |
| `node .loom/validate.mjs check` passes | ran | evidence/validate-check.txt |

## Unsure choices

None.

## Undo

Revert the single version commit of this work item before the tag is pushed, or delete the branch. After a release is published, delete the release and the tag on GitHub by hand.

## Needs you

Run these commands in the repository folder when you are ready to publish:

```
git push origin main
git tag -a v1.0.1 -m "CapsLang 1.0.1"
git push origin v1.0.1
```

Then check the Actions page for the build and release runs, and the Releases page for the installer. The release workflow has not run on GitHub before this tag, so the first run may need a small fix.

## Lessons

A version edit is all this needed, but the release path is still unproven on GitHub. Watch the first run of the release workflow.
