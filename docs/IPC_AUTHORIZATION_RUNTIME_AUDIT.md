# Public AI native IPC authorization audit

Status: implementation checklist; not a security sign-off. This document separates the global Tauri invoke filter, command inventory parity, command-specific runtime authorization and behavioral denial tests.

Canonical cross-chat status and PR inventory: [Engineering Audit & Implementation Register](ENGINEERING-AUDIT-REGISTER.md).

## Current boundary observed on main

The global `guard_ipc_invoke` performs first-layer checks: the command has a registered policy class, the caller is the main webview at an approved packaged/development origin, and peer-preview commands are limited to explicitly enabled debug builds.

The current `check_native_ipc_policy_map.py` compares registered default and peer-preview handlers against policy classes and the security manifest. This is useful inventory/drift detection. The native IPC policy workflow also runs reviewed source-order guards, and a separate regression test pins selected high-risk classifications.

**None of these static checks is a capability grant or runtime authorization proof.** A command classified as `LocalMutation`, `NativeConsent`, or `ScopedLocalRead` is not thereby authorized to access a path, mutate persistent state, start a model download, or transfer data. Each handler still needs its own runtime scope, capability, consent and denial-before-side-effect evidence.

## Required command-level review

For each registered command, reviewers must record:

| Field | Required evidence |
|---|---|
| Caller and entry point | Tauri command registration and all alternate/native invocation paths |
| Data scope | Exact selected file/folder, local database row set, model ID, or provider scope |
| Authorization | Shared capability/policy API invoked by the handler, not UI visibility or caller booleans |
| Consent | Native confirmation or persisted, revocable, task-scoped grant where the operation requires it |
| Side effects | Filesystem, SQLite, keyring, process, model pull, network, OS integration |
| Ordering | Validate and authorize before receipt reservation when reservation itself is a durable write; reserve the required receipt before all subsequent durable/external effects |
| Cancellation | Cancellation checked before work and propagated into blocking/async operations; bounded cleanup |
| Limits | Input/output bytes, time, concurrency, memory, recursion and result counts |
| Failure mode | Missing, stale, corrupt or unavailable policy state fails closed |
| Receipt | Stable operation ID, intent/scope, outcome and timestamps; no prompts, file contents, credentials, secrets or unnecessary paths |

## First high-risk handler batch

Review these handler groups independently and add negative tests before changing implementation:

1. **Filesystem:** `process_selected_folder`, `find_local_files`, `find_duplicate_files`, `find_large_files`, `find_recent_files`. Prove selected-root binding, canonical identity, symlink/junction/reparse handling, race-safe open, cancellation and no traversal before authorization.
2. **Document/PDF:** `execute_document_workflow`, `process_selected_document`, `process_selected_pdf`, `analyze_text_file`, `summarize_selected_text`, `translate_text_local`. Prove model/input validation, capability checks, worker resource limits and cancellation before decode/inference.
3. **Model runtime:** `pull_ollama_model`, `execute_local_ai_task`, `run_local_model_task`. Prove explicit user intent for downloads, model ID/host validation, redirect/proxy restrictions, bounded time/body, task cancellation and truthful mock-vs-real inference status.
4. **External transfer:** `execute_cloud_ai_task`. Prove data classification, exact recipient disclosure, task-scoped approval and no request construction before approval.
5. **Persistent state:** history, cache, reminders, cloud budget, trusted-peer/device identity. Prove receipt ordering, atomic transaction behavior, key-vault failure handling, explicit user confirmation for sensitive mutations and metadata minimization.

## Test requirements

- Add table-driven tests for every registered command and fail when a new registration is not represented.
- For every sensitive handler, test missing consent, stale/revoked capability, malformed or out-of-scope path, policy-store error, receipt-capacity failure and cancellation.
- Assert denial occurs before the observable side effect (filesystem write/open, SQLite mutation, keyring mutation, model pull or HTTP request), not merely that an error is returned.
- Exercise both normal UI invocation and any alternate/native entry point.
- Keep source-order guards as regression tripwires only; pair them with behavioral tests. A source marker is not proof of runtime authorization.
- Record exact commit, platform, test command, result and evidence. Do not label a test as device-verified when it ran only in hosted CI.

## Merge and release gates

- Security-sensitive changes require independent review and exact-head CI.
- Do not merge based only on a green source-order checker or policy/manifest parity.
- Keep peer-preview commands unavailable in production builds until a separate threat review authorizes them.
- Keep cloud transfer disabled unless the user's explicit task-scoped approval is valid.
- Do not claim issue #120 complete until the command matrix, denial-before-side-effect tests, receipt coverage and alternate invocation review are all complete.

## Current coordination notes — 4 December 2026

- The canonical register is the source of truth for open PRs, stale-branch reconciliation and exact implementation status; do not maintain a second conflicting PR inventory here.
- PR #522 merged the cloud-budget approval-order guard. It keeps the fresh native approval and denial-before-receipt/transaction sequence under a static ordered regression guard.
- Consolidated IPC safety work is in PR #543: it combines local preflight receipts, history receipt privacy, destructive history confirmation/input-order tests, and cancellation-first selection in all five cancellation-sensitive `tokio::select!` blocks. Exact-head CI is pending. PRs #526, #527 and #540 are superseded by #543; do not merge them independently. Preserve their branches until #543 passes, then close them as superseded.
- PR #538 adds a separate high-risk IPC policy-classification regression test. It is complementary to #543 but remains a static classification guard, not runtime authorization proof.
- PDF work is consolidated in PR #545: it removes unreachable Windows/macOS branches from the Linux-only worker and adds a fail-closed test for unsupported platforms. It does not enable Windows/macOS extraction. PRs #534 and #539 are superseded by #545 after its exact-head CI passes.
- PR #535 is a metadata/preferences contract only for optional Security Watch notifications. The metadata payload now uses allowlisted summary codes and private validated fields; it adds no provider, transport, queue or delivery UI.
- PR #530 is the Cargo-generated Public desktop `pin-project-lite 0.2.19` lockfile refresh; exact-head platform and RustSec checks remain required.
- PR #528 was closed as superseded by #522 because its patch moved ordered markers into an unordered presence check. Do not merge it.
- Stale PRs #484, #486, #487, #488, #491 and #497 were closed after their relevant work was transplanted or consolidated; their branches remain for traceability.
- Public issue #120 remains open. The 45 default / 7 peer-preview command inventory is not equivalent to a completed authorization matrix or runtime denial-before-side-effect proof.
- Dependency remediation is tracked separately in issue #542; the current desktop audit still reports eight allowed RustSec warnings pending #530 and further coordinated migrations.
- This checklist does not modify runtime authorization behavior and does not close #120.
