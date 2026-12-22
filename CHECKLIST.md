# Checklist fs-lib-package-command

What is left to complete THIS repo (see the central checklist for items that change several repos).

- [x] 2026-12-15 Port to the 0.7.0 contracts (`Refusal`, `Command`, `Staged`, `Fingerprint`, `Purpose`).
- [ ] Say which 0.7.0 problem kind each refusal word maps to (`failed` 502, `refused`, `cancelled` are still own words beside the contract's kind list).
- [ ] 2026-12-15 Bound the stderr text in `failed()` (maximum length) and decide who may see it (caller only, or also the log).
- [ ] 21.12. Bounded error output · Bound the stderr text returned by failed() and decide who may see it
- [ ] 21.12. Development pin by revision · The package command library is a development pin by revision, not served by the registry; the system program library stays at an old revision
- [ ] 21.12. Files over 200 lines · Five files in the package command library are over the soft 200-line limit (warnings only)
- [ ] 21.12. Gate after the install job change · New head, CI, land row, then repeat the fresh container check of starter, tasks and the open app, then the tag row
- [ ] 21.12. Install job tests · Tests: send then drop connection at once and install with one commit; connection ending between notes and commit does not stop the job; stop from a second connection before commit changes nothing; another connection of same person cannot commit into the job
- [ ] 21.12. Other own refusal words kept · Own words refused, cancelled and other failure words stay as they are; a card tracks them
- [ ] 21.12. Package-system part lifted from the package-command library · Formats and transaction types become a named part; the native door stays written once
- [ ] 21.12. Real apt-get may stop half way; only fakes tested · dnf is atomic, but apt can stop half way through a transaction, and failure tests use fakes, so the failed answer for partial runs is unproven
- [ ] 21.12. Refuse runs and module seats in the install job · The job refuses a sender with a run or a module seat and notes nothing; a sender-maker in the contract replaces the copying function
- [ ] 21.12. Stop of the job until the commit · The person can still stop the install until right before the commit, also from a new connection
- [ ] 21.12. Transaction answer for a system package updated after the note · such a package is never downgraded and the commit answers failed with positions; behaviour needs confirmation (decision needed)
- [ ] 21.12. Transaction lock duty: caller must hold the locks of every package in a transaction · the commit command does not name the packages, so the caller must lock them all during the commit
- [ ] 21.12. Write that fails halfway is not proven · a write that fails halfway relies on tempfile's drop and is untested; only an unusable folder is tested
- [ ] 21.12. Create the new library repos fs-lib-package-command and fs-lib-system-program with a basic setup (32 decided); only system-program has a main commit so far, and the release signing rules wait until the first tag · proposed repo: fs-lib-package-command, fs-lib-system-program
- [ ] 22.12. E5 Release first: tag and registry line (allowed-sources.txt in fs-crates), so fs-os-rpm, fs-os-deb and fs-os-targz can pin a VERSION instead of the git revs 3dfe120 and 6424330 of this repo (design-error review E5; CLAUDE.md §13, §4b). The OS packages also pin the kernel crates by git rev 90f14a5 because this lib does: move this lib to the registry kernel crates 0.7.18 in the same release, then the three OS packages follow in one round.
