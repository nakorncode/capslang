---
id: 01
status: done
blocked_by: []
owns: [README.md]
verify: none
test_first: false
---

# Write README.md

## Goal

README.md describes CapsLang, links to the latest release, and explains each tray menu setting.

## Acceptance

- [x] README.md has the parts in the order of decision D1 of the spec, without a license part.
- [x] It links to https://github.com/nakorncode/capslang/releases/latest and names a Windows installer.
- [x] It names each tray entry: Enabled, "Shift + CapsLock keeps CapsLock", "Ctrl + CapsLock keeps CapsLock", "Alt + CapsLock keeps CapsLock", and "Start with Windows" with Off, Low, High and Highest.
- [x] It names `cargo build --release` and `target\release\CapsLang.exe`.

## Notes

Write it yourself in plain English. Level meanings: Low is started from the current user's Run key after sign-in, normal rights and priority. High is a scheduled task at sign-in with normal rights and above-normal priority. Highest is a scheduled task at sign-in with the highest run level and high priority, so it also works inside administrator windows. High and Highest and removing them show one Windows permission prompt. Settings are saved in the current user's registry under Software\CapsLang. The program is a per-user tray program, one copy at a time; Exit is in the tray menu. Defaults: enabled, all three modifier entries checked, startup Off.

## Evidence

No per-task run; the review's full check proves this task.

