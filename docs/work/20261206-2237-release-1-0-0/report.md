---
work_item: 20261206-2237-release-1-0-0
created: 2026-12-06T22:39:00+07:00
---

# Report: Prepare version 1.0.0 and its release page

## Result

The package is now version 1.0.0, and a new workflow named release is ready. When you push a tag such as v1.0.0, it checks that the tag matches the version, runs the tests, builds the program and the installer, and creates the GitHub release page with the installer attached. The README already links to the latest release page. Nothing has been pushed: the repository has no remote yet, and the steps to publish are yours.

## Try it

1. Create the empty repository nakorncode/capslang on GitHub if it does not exist yet.
2. Run the commands under Needs you, one at a time.
3. Open the Actions page and wait for the build and release runs to finish.
4. Open the Releases page and check that the installer for 1.0.0 is attached; then follow the README link.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Cargo.toml and Cargo.lock show 1.0.0; build and test pass | ran | evidence/full-check.txt |
| release.yml triggers on v plus three numbers, contents write only, checks tag against version, builds installer, creates release with installer | person | Read and found correct; the workflow cannot run here. A person checks the first tag push on the Actions page |
| README.md links to releases/latest | read | README.md line 7 |
| Report lists the owner's commands and Actions checks | person | The report is written at close; the lead must include it |
| `node .loom/validate.mjs check` passes | ran | evidence/full-check.txt |

## Unsure choices

- D6: the release is not marked as a pre-release. If wrong, the first build may be better shown as a pre-release; edit one flag in the release workflow, or edit the release on GitHub.

## Undo

Revert the single commit of this work item before it is pushed, or delete the branch. After a release is published, delete the release and the tag on GitHub by hand.

## Needs you

Run these commands in the repository folder. They publish the repository, so run them only when you are ready.

```
git remote add origin https://github.com/nakorncode/capslang.git
git push -u origin main
git tag -a v1.0.0 -m "CapsLang 1.0.0"
git push origin v1.0.0
```

Then check on the Actions page that the build workflow and the release workflow succeed. Neither workflow nor the installer script has run anywhere yet, so the first run may need a small fix. Also do a reverse image search and a trademark check for the logo before publishing.

## Lessons

Nothing here can be run without pushing, so the release steps are unproven. Test the release path on a throwaway tag in a private repository first if a failed public release would be a problem.
