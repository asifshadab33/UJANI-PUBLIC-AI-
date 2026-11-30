# UJANI Public AI — engineering batch register (30 November 2026)

Status: engineering coordination record. This file is not a release-readiness declaration.

## Product invariants

- Local-first is the default. External assistance requires fresh, explicit user approval for the exact transfer.
- Fortress currently blocks UJANI cloud-gateway requests; it is not an OS-enforced network sandbox.
- Worker and Partner remain unavailable until authentication, consent, bounded contracts, isolation, cancellation, validation and audit pass end-to-end.
- Do not silently start Ollama, download models, run inference, or transmit prompts on launch.
- Do not bundle an antivirus, firewall or quarantine system; integrate with existing OS/customer-selected protections and disclose missing/outdated protection where supported.

## Active engineering batches

| Batch | Existing work | Next action | Exit evidence |
|---|---|---|---|
| P0-A — dependency/security stack | PR #499 patches curve25519-dalek 5.1.0; PR #500 and #496 are stacked on its branch | Review and merge #499 first only after exact-head checks remain green; then retarget/rebase dependent PRs in dependency order. Do not merge a stale head. | Exact head SHA, required CI/CodeQL/native/Android/installer-size checks, no unresolved review blockers. |
| P0-B — native IPC authorization | Issue #120; PR #495 inventory/policy/manifest parity and source-order guards | Keep static parity as drift detection only. Continue command-by-command runtime authorization tests: identity, capability, fresh consent, denial-before-side-effect, cancellation, concurrency and receipt semantics. | Negative tests for every high-risk command; independent review; no static checker described as runtime proof. |
| P0-C — PDF/navigation reliability | Issue #70 | Reproduce freeze with build SHA, OS/version, input characteristics and sanitized logs. Run installed-package matrix B-01..B-10 and navigation/recovery D-01..D-07 on supported OSes; isolate decoder work off UI thread and enforce bounded input/output/time/memory. | Recorded platform-specific test evidence; failures retain reproduction artifacts. No device pass is inferred from unit tests. |
| P0-D — dependency maintenance | Issue #73 | Triage the seven allowed transitive warnings individually; coordinate GTK/Tauri, PDF extractor and keyring/Secret Service compatibility before upgrades. | No blanket suppressions; locked dependency audit and cross-platform build/test evidence. |
| P1-A — onboarding and user support | PR #496 | Review privacy and first-run behavior; preserve explicit user-triggered runtime/model inspection and offline help. | Fresh-install, dismiss/reopen, storage-failure and offline behavior tests. |
| P1-B — model readiness | Existing model inventory/preflight work | Keep managed downloads disabled until registry identity, exact digest, licence, size, daemon storage path and free-space checks are independently verified. Improve clear manual Ollama setup guidance. | Negative tests prove no network/store side effect on missing or contradictory evidence. |

## Merge and change-control rules

1. Check existing PRs/issues and changed-file overlap before starting a new slice.
2. Keep independent batches on separate branches; preserve explicit dependency order for stacked PRs.
3. Re-read the exact PR head and all required checks immediately before merge.
4. Do not claim signed installer, installed-device, physical Fortress isolation, or release evidence unless those exact tests ran.
5. For runtime hangs, collect build SHA, OS/version, sanitized logs and a minimal reproduction before changing concurrency or recovery logic.
6. Keep user data, prompts, file contents and credentials out of diagnostic receipts and logs.

## Current limitations / release holds

- Public AI is not declared production-ready by this register.
- PDF installed-package tests and physical-device reliability remain unverified until evidence is recorded.
- Fortress is not a complete OS network sandbox.
- Managed model downloads remain disabled pending artifact and storage verification.
- Worker/Partner execution and arbitrary remote code execution remain disabled.
- A green static inventory guard does not prove runtime authorization.

## Auditor evidence checklist

For every claim, record repository, PR, exact commit SHA, workflow/run URL, OS/architecture, test command, result, and whether the evidence is unit, CI, integration, or installed-device level. Mark missing evidence as NOT RUN or BLOCKED, never PASS.
