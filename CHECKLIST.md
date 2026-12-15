# Checklist fs-lib-package-command

What is left to complete THIS repo (see the central checklist for items that change several repos).

- [x] 2026-12-15 Port to the 0.7.0 contracts (`Refusal`, `Command`, `Staged`, `Fingerprint`, `Purpose`).
- [ ] Say which 0.7.0 problem kind each refusal word maps to (`failed` 502, `refused`, `cancelled` are still own words beside the contract's kind list).
- [ ] 2026-12-15 Bound the stderr text in `failed()` (maximum length) and decide who may see it (caller only, or also the log).
