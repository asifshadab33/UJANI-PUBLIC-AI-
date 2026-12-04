# Public AI native IPC authorization audit

Status: implementation checklist; not a security sign-off. Current feature/PR status is maintained in the [canonical UJANI Engineering Audit & Implementation Register](ENGINEERING-AUDIT-REGISTER.md). This document deliberately separates the global Tauri invoke filter from command-specific authorization.

## Current boundary observed on main

The current `guard_ipc_invoke` performs three first-layer checks: command has a registered policy class, caller is the main webview at an approved packaged/development origin, and peer-preview commands are limited to explicitly enabled debug builds. This is useful defense in depth, but the policy enum is not itself a capability grant. A command classified as `LocalMutation` or `NativeConsent` is not thereby authorized to access a path, mutate persistent state, start a model download, or transfer data.

The command inventory test checks a hand-maintained list against `ipc_command_policy`; it does not independently prove that every Tauri registration is present in that list or that every handler enforces its own scope and consent.

## Required command-level review

For each registered command, reviewers must record:

| Field | Required evidence |
|---|---|
| Caller and entry point | Tauri command registration and all alternate/native invocation paths |
| Data scope | Exact selected file/folder, local database row set, model ID, or provider scope |
| Authorization | Shared capability/policy API invoked by the handler, not UI visibility or caller booleans |
| Consent | Native confirmation or persisted, revocable, task-scoped grant where the operation requires it |
| Side effects | Filesystem, SQLite, keyring, process, model pull, network, OS integration |
| Ordering | Validation, authorization and consent must precede receipt reservation where reservation itself is a durable write; all other durable/external effects must follow required receipt reservation |
| Cancellation | Cancellation checked before work and propagated into blocking/async operations; bounded cleanup |
| Limits | Input/output bytes, time, concurrency, memory, recursion and result counts |
| Failure mode | Missing, stale, corrupt or unavailable policy state fails closed |
| Receipt | Stable operation ID, intent/scope, outcome and timestamps; no prompts, file contents, credentials, secrets or unnecessary paths |

## First high-risk handler batch

Review these handler groups independently and add negative tests before changing implementation:

1. Filesystem: `process_selected_folder`, `find_local_files`, `find_duplicate_files`, `find_large_files`, `find_recent_files`. Prove selected-root binding, canonical identity, symlink/junction/reparse handling, race-safe open, cancellation and no traversal before authorization.
2. Document/PDF: `execute_document_workflow`, `process_selected_document`, `process_selected_pdf`, `analyze_text_file`, `summarize_selected_text`, `translate_text_local`. Prove model/input validation, capability checks, worker resource limits and cancellation before decode/inference.
3. Model runtime: `pull_ollama_model`, `execute_local_ai_task`, `run_local_model_task`. Prove explicit user intent for downloads, model ID/host validation, redirect/proxy restrictions, bounded time/body, task cancellation and truthful mock-vs-real inference status.
4. External transfer: `execute_cloud_ai_task`. Prove data classification, exact recipient disclosure, task-scoped approval and no request construction before approval.
5. Persistent state: history, cache, reminders, cloud budget, trusted-peer/device identity. Prove receipt ordering, atomic transaction behavior, key-vault failure handling, explicit user confirmation for sensitive mutations and metadata minimization.

## Test requirements

- Add table-driven tests for every registered command and fail when a new registration is not represented.
- For every sensitive handler, test missing consent, stale/revoked capability, malformed or out-of-scope path, policy-store error, receipt-capacity failure and cancellation.
- Assert denial occurs before the observable side effect (filesystem write/open, SQLite mutation, keyring mutation, model pull or HTTP request), not merely that an error is returned.
- Exercise both normal UI invocation and any alternate/native entry point.
- Keep source-order guards as regression tripwires only; pair them with behavioral tests. A source marker is not proof of runtime authorization.
- Record exact commit, platform, test command, result and evidence. Do not label a test as device-verified when it ran only in hosted CI.

## Merge and release gates

- Security-sensitive changes require independent review and exact-head CI.
- Do not merge based only on a green source-order checker.
- Keep peer-preview commands unavailable in production builds until a separate threat review authorizes them.
- Keep cloud transfer disabled unless the user's explicit task-scoped approval is valid.
- Do not claim issue #120 complete until the command matrix, denial-before-side-effect tests, receipt coverage and alternate invocation review are all complete.

## Current coordination snapshot — 4 December 2026

- Issue #120 remains open. The 45 default handlers and 7 peer-preview handlers are inventory-mapped, but inventory parity and static source-order checks are not runtime authorization proof.
- Public PR #522 merged the cloud-budget approval-order guard. The current handler requires fresh native approval for increases and transaction-time comparison of the previous/requested limits; decline returns before receipt reservation and database write.
- Public PR #526 is the fresh-main local inference preflight receipt change. It records bounded pre-dispatch outcomes without prompt/model content and rechecks cancellation after queue admission; exact-head CI is pending.
- Public PR #527 is the fresh-main history receipt privacy regression. It verifies serialized history receipts contain operation metadata and byte lengths, never prompt/output content; exact-head CI is pending.
- Public PR #529 adds high-risk policy-classification regression tests; exact-head CI is pending.
- Older PRs #484, #486, #487 and #497 are stale/superseded or being reconciled. Do not merge them independently; preserve their branches and use the fresh-main replacements.
- PR #523 and #524 were closed as superseded after #522 changed main; their audited work was recreated in #526 and #527.
- This audit checklist is additive and does not itself modify runtime authorization behavior. Keep #120 open until every registered command has caller/scope/consent/side-effect/cancellation/receipt/denial evidence, including alternate invocation paths.
