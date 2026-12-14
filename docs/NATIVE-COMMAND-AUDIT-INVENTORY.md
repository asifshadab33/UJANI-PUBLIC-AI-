# Native IPC Command Inventory — UJANI Public AI

Status: **inventory baseline; security audit in progress**  
Scope: Tauri command surface registered by `apps/desktop/src-tauri/src/lib.rs` on the `main` branch, plus the peer-preview command extension.

> This document is not a declaration that every command is already authorized correctly. It records the IPC inventory and identifies the review obligations. Do not treat the presence of a UI control, hidden menu item, or caller-supplied flag as an authorization boundary. Sensitive side effects must be gated in native code.

## Global native IPC boundary

All registered invokes now pass a native guard before the generated command handler runs. The guard requires the `main` webview and an exact packaged Tauri origin (`tauri://localhost` or `http://tauri.localhost`). The exact local Vite origin and the build-configured `TAURI_DEV_HOST` address are accepted only in debug builds, supporting mobile-device development without allowing arbitrary runtime origins. URL-read failures, untrusted windows/origins and unclassified commands are rejected before handler dispatch.

The native source also classifies each command as read-only, scoped local read, local mutation, native-consent, external-transfer or peer-preview. CI compares that registry with the actual default and peer-preview handler expansions, so adding or removing a command without updating its policy classification fails closed.

This is a first-layer origin/command-coverage boundary, not proof of per-operation authorization. Folder scope, fresh capabilities, task cancellation, local receipts, native OS confirmation and explicit external-transfer policy must still be enforced inside the command handlers. A compromised renderer executing inside the trusted local origin remains in scope for CSP/XSS defence and handler-level validation.

## Inventory source and count

The current `ujani_invoke_handler!` registration contains **45 statically named command entries**, plus a feature-supplied peer-command expansion. The main native source also contains 24 directly annotated command functions; module-level commands are registered by qualified module path. The inventory must be refreshed whenever the handler or command modules change.


## Tauri plugin invocation surfaces outside the app command registry

The following APIs are exposed through Tauri plugin capability files rather than the 45-command UJANI handler inventory. They are separate permission-gated invocation surfaces and must not be assumed covered merely because the app-command manifest is complete.

| Plugin surface | Capability grant | Caller / effect | Consent and receipt status |
|---|---|---|---|
| Updater | No frontend updater permissions in `apps/desktop/src-tauri/capabilities/desktop-updater.json` | `UpdateNotice.tsx` invokes `check_signed_update` and `install_signed_update`; native Rust uses Tauri `UpdaterExt`. | Metadata checks are manual-only. Installation rechecks the exact displayed version, requires native Yes/No confirmation, reserves receipt capacity before package download, verifies the signature and records bounded outcome metadata on normal return. Windows installer exit/restart recovery remains pending. |
| Process restart | `process:allow-restart` in `apps/desktop/src-tauri/capabilities/default.json` | `UpdateNotice.tsx` calls `relaunch()` only after the native install command returns successfully; no shell or arbitrary process execution is exposed. | Windows installer process exit is handled by the native updater; macOS/Linux return to the frontend for explicit relaunch. Device verification remains pending. |

A static regression guard requires exactly one native metadata-check call site, reachable through the explicit user-action event, rejects startup checks and frontend updater-plugin invocation, and preserves the separate install click. The desktop updater capability has an empty permission list; native commands use `UpdaterExt`, require native confirmation and reserve receipt capacity before download/install. This is source-level CI evidence only; it does not replace Tauri runtime permission tests, signed-update device testing or Windows restart receipt recovery.


## Registered command inventory

| Area | Registered command |
|---|---|
| Capability and planning | `get_capability_snapshot` |
| Capability and planning | `get_tool_catalogue` |
| Capability and planning | `plan_local_operation` |
| Capability and planning | `plan_task_workflow` |
| Capability and planning | `get_model_recommendation` |
| Capability and planning | `get_ollama_status` |
| Capability and planning | `get_device_info` |
| Capability and planning | `list_local_models` |
| Capability and planning | `evaluate_task_route` |
| Local runtime / model | `pull_ollama_model` |
| Local runtime / model | `execute_local_ai_task` |
| Local runtime / model | `run_local_model_task` |
| Local runtime / model | `run_local_task` |
| Local runtime / model | `cancel_active_task` |
| Documents and text | `execute_document_workflow` |
| Documents and text | `process_selected_document` |
| Documents and text | `process_selected_pdf` |
| Documents and text | `analyze_text_file` |
| Documents and text | `summarize_selected_text` |
| Documents and text | `translate_text_local` |
| Documents and images | `inspect_image_file` |
| Cloud | `execute_cloud_ai_task` |
| Filesystem | `folder_import::process_selected_folder` |
| Filesystem | `local_search::find_local_files` |
| Filesystem | `everyday_tools::find_duplicate_files` |
| Filesystem | `file_insights::find_large_files` |
| Filesystem | `recent_files::find_recent_files` |
| OS information | `everyday_tools::get_local_clock` |
| Search cache | `search_cache::get_local_search_cache_settings` |
| Search cache | `search_cache::list_recent_local_searches` |
| Search cache | `search_cache::set_local_search_cache_settings` |
| Search cache | `search_cache::clear_local_search_cache` |
| Task history | `history::get_task_history_settings` |
| Task history | `history::set_task_history_enabled` |
| Task history | `history::save_task_history` |
| Task history | `history::list_task_history` |
| Task history | `history::delete_task_history` |
| Task history | `history::clear_task_history` |
| Local reminders | `reminder_store::manage_local_reminders` |
| Receipts and cloud budget | `security_store::verify_execution_receipt_ledger` |
| Receipts and cloud budget | `security_store::list_execution_receipts` |
| Receipts and cloud budget | `security_store::get_cloud_budget_status` |
| Updater | `check_signed_update` |
| Updater | `install_signed_update` |
| Receipts and cloud budget | `security_store::set_cloud_budget_limit` |
| Updater receipts | `security_store::begin_updater_install_receipt` |
| Updater receipts | `security_store::complete_updater_install_receipt` |
| Security Centre | `get_security_provider_status` |
| Security Centre | `get_defender_status` |

### Read-only local model discovery boundary

`get_ollama_status` reads OS CPU/RAM information and contacts only `127.0.0.1:11434`. It uses bounded `/api/tags` (maximum 512 installed models; existing 2 MiB response ceiling), `/api/show` (maximum 32 models, four concurrent requests, three seconds per request and an eight-second aggregate deadline), `/api/version` (two seconds) and `/api/ps` (three seconds). Redirects and environment proxies are disabled by the existing Ollama client. The command does not send prompts, files, paths or credentials; it does not start/stop a runtime or expose a listening endpoint. The separate `get_model_recommendation` command requires runtime-reported chat capability and context capacity at least equal to the configured Ollama `num_ctx`, plus an advisory RAM-fit estimate; it does not infer reasoning, coding or language quality. Current main uses `NUM_CTX=4096`; the hardware-aware model guidance and bounded context change are already present. The `model_runtime.rs` adapter remains a deterministic test mock, not real inference. GPU evidence means only Ollama-reported active model VRAM allocation; total VRAM, NPU and storage remain unknown.

### Conditional peer-preview surface

The handler macro accepts seven additional commands only when the opt-in `peer-preview` Cargo feature is enabled. They are not registered in normal builds:

| Area | Conditional command (peer-preview only) |
|---|---|
| Peer trust | `security_store::enroll_trusted_peer` |
| Peer trust | `security_store::revoke_trusted_peer` |
| Peer trust | `security_store::list_trusted_peers` |
| Peer envelope | `security_store::verify_and_claim_peer_envelope` |
| Device identity | `device_identity::get_or_create_device_identity` |
| Device identity | `device_identity::rotate_device_identity` |
| Device identity | `device_identity::sign_peer_task_envelope` |

These commands must remain unavailable in normal builds unless the opt-in feature is deliberately enabled. Their authorization, replay, persistence, revocation and receipt requirements remain part of the audit.

## High-priority findings to close

1. **Security provider status:** PR #121 merged on 2026-11-09 and adds fresh native, scope-specific confirmation with fail-closed handling. Its recorded CI/CodeQL/installer checks passed on head `eeabbb9ec18b4d656791a97dd5976e6327ec9df9`; Windows Security Center device smoke validation is still outstanding. This closes that targeted bypass, not the full command audit in #120.
2. **Model download:** Current main's `pull_ollama_model` now fails closed before any download or consent prompt because `model_download_preflight_ready()` is deliberately false. UJANI cannot independently verify the exact upstream artifact digest, licence, download size, or the actual model-store path and free space used by the Ollama daemon. The UI permits a candidate name for manual setup only; users may install through their trusted Ollama interface and then refresh UJANI's local inventory. Do not re-enable UJANI-managed downloads until artifact provenance and daemon-store disk preflight are verifiable. The Ollama adapter still bounds requests, progress, cancellation and response handling; these controls do not prove that the daemon immediately aborts downstream registry traffic. Supported-platform allow/deny/timeout/cancel-dialog and daemon-stop behavior remain device-validation items.
3. **Cloud execution — partial policy wiring:** the BYOK cloud command now requires an explicit user-declared data class (`public`, `internal`, `confidential`, or `restricted`) and calls the shared `policy_gate::evaluate_registered_external_transfer` allowlist and data-class policy before native confirmation or network dispatch. The only currently registered generic external operation is `cloud.ai.generate`; unknown operation IDs fail closed. Unknown/unclassified values fail closed; confidential/restricted values are denied by the generic gateway even if the user checks approval; public/internal still require task-scoped approval and the native confirmation dialog. The selected class is included in the UI approval snapshot, native confirmation text and approval-ID digest. This is a user declaration, not automatic content classification or DLP; the native dialog exposes the declared class and prompt preview so the user can correct or reject it. Other native command routes still need their own complete mappings and negative tests.
4. **Filesystem operations:** verify user-selected scope, path canonicalisation, symlink/reparse-point handling, bounded traversal, cancellation, output limits and no OS-wide scan.

   **Current native preflight slice (2026-11-15):** `local_search::find_local_files`, `everyday_tools::find_duplicate_files` and `file_insights::find_large_files` now use shared active-task registration, obtain a bounded OS-only CPU/memory/PDF capability snapshot (without probing Ollama, models or GPUs), and require their registered local operation before opening the native folder picker. PDF-text search additionally requires `file.search.pdf_text`. The operation catalogue now carries command-specific memory and wall-clock budgets so the shared gate matches the 600-second local-search deadline. The OS picker remains the scope/consent boundary; no webview-supplied path is accepted. When encrypted search caching is enabled, its SQLite upsert reserves and persists a metadata-only `search_cache.store` receipt whose input digest covers only non-sensitive operation flags; selected paths and query text are excluded rather than hashed. Cache/receipt failure is surfaced as a warning while preserving the live search result. These are source-wiring improvements, not proof of every denial-before-side-effect path, filesystem isolation, Windows ACL behavior or physical-device enforcement.

### Selected-file metadata IPC slice (2026-11-16)

`analyze_text_file` and `inspect_image_file` are source-reviewed as pure local parsers: the intended UI flow supplies content from a user-selected file, but native IPC treats every argument as untrusted; neither command opens a filesystem path nor contacts a runtime or network service. Text analysis is capped at 1 MiB. Image inspection reads at most a 64 KiB header and rejects a declared original size above 20 MiB; it does not decode pixels. Both routes now share the core pathless display-name validator, rejecting path separators and control characters (and Windows drive/stream separators). CI checks that the native IPC commands continue to delegate to these bounded core parsers. This closes only these two input-validation paths; it does not complete issue #120 or the wider authorization, receipt and denial-matrix review.

### Current filesystem race boundary — Windows release blocker

PR #231 merged the selected-root-safe reopen path and a regression for replacing the selected root with a symlink after enumeration. `folder_import.rs` now calls `safe_fs::open_regular_file_under_root`. On Linux and macOS (`cfg(unix)`), this helper starts from `/` and opens every ancestor with handle-relative `openat`, `O_DIRECTORY|O_NOFOLLOW`, and the final file with `O_NOFOLLOW`; tests reject symlinked ancestors and selected-root replacement. This closes the documented path-component replacement route for those Unix builds, subject to platform device verification.

PR #255 adds a Windows-specific handle-relative implementation in `safe_fs.rs`: it opens the local drive root and each selected-root ancestor as a handle, rejects reparse points, and resolves each child through its pinned parent handle with `NtCreateFile` and `FILE_OPEN_REPARSE_POINT`. UNC paths, mapped network drives and unsupported device namespaces fail closed rather than falling back to path reopening. Windows regression tests cover a selected root replaced by a junction and an ancestor junction installed after the root handle is pinned. This change is not yet release evidence: exact-head Windows/Linux/macOS CI and physical Windows junction/reparse-point tests must pass before closing the P0 gate. The change does not claim to solve every filesystem race or other Windows filesystem API.
### PDF worker isolation — configured, not device-verified

The sidecar launcher configures OS controls (Unix resource limits, Linux `no_new_privs`/seccomp, macOS `sandbox-exec`, Windows Job Object memory/CPU/kill-on-close). On Windows, Job Object assignment occurs after the launcher starts, although the parent withholds untrusted PDF bytes until assignment succeeds; this is a reduced race window, not atomic process creation. These controls constrain the PDF worker, not the full application. The capability snapshot reports `pdf.worker.resource_limits` as **Unknown** until a non-destructive enforcement probe verifies the real process limits. More importantly, no platform currently has a deny-by-default filesystem-read boundary: the worker retains the current user's file-read permissions, so a parser compromise may read accessible files. The snapshot reports `pdf.worker.filesystem_isolation` as **Unavailable**. Linux seccomp and macOS `sandbox-exec` configure network denial but remain **Unknown** pending device verification; Windows Job Objects do not block network, so `pdf.worker.network_isolation` is **Unavailable** there. Do not treat source configuration or a green compile as proof of runtime enforcement or full sandboxing.
5. **Persistent state and receipts:** The per-command policy/approval and denial-before-side-effect audit remains open. The optional enabled search-cache write now uses `search_cache.store` metadata-only receipt wiring; SQLite commit and receipt persistence remain separate operations, so crash-atomicity is not claimed. The cloud-budget ceiling still requires fresh native confirmation for increases and rechecks the approved previous limit and exact requested new limit inside the transaction; decreases do not require elevation. Public PR #231 merged at `08f93d63b11f15b6084363f142ec8f60410527aa`; its exact head `3732706b34297720951ff21f14eb9ecca3ffc310` passed CI (`43188378713`), CodeQL (`43188378691`), Android compatibility (`43188378504`), installer-size audit (`43188378814`), unsigned preview installer (`43188378749`) and security-sensitive change watch (`43210074685`). It adds schema-v3 metadata-only outcome receipts for managed-task success/failure/cancellation/timeout, cloud attempts, model downloads, history/cache mutations, cloud-budget changes and peer enrollment/revocation/replay claims; it reserves receipt capacity before wrapped mutations. Device-identity create/rotation is serialized through SQLite `BEGIN IMMEDIATE` and rechecks the approved fingerprint under lock. `scripts/check_sensitive_command_receipts.py` is a static CI regression guard, not proof of runtime authorization or every denial-before-side-effect path. SQLite does not make OS credential-vault writes and receipt persistence one atomic transaction, and no hardware-backed identity attestation is claimed. History save IPC validates prompt/output sizes and metadata before receipt reservation; its receipt digest contains only mode/model/kind and byte lengths, never prompt/output content or content hashes. History listing's legacy migration and retention cleanup are also wrapped in a metadata-only receipt whose output metadata contains only the entry count. If the OS-vault key is missing while history rows exist, the database is preserved and no replacement key is created; trusted key backup/recovery and cross-platform vault recovery tests remain open. History uses AES-256-GCM v3 with AAD bound to row ID, column, mode, model, kind and creation time; tests cover ciphertext/metadata tampering and legacy v1/v2 migration. Search cache uses AES-GCM AAD scoped to selected-folder ID, request key and field kind; paths, queries, inventory and payload are encrypted, caching is disabled by default, retention defaults to 30 days, and bounds are 50 entries/10 MiB. Cache hits are hints and callers must re-open files. History/cache directories and SQLite files receive restrictive 0700/0600 permissions on Unix; Windows ACL behavior and any history-export path still require verification. Receipts must not contain prompts, document contents, credentials or other secrets.
6. **Peer preview:** verify feature gating at compile time and runtime; no default-build registration, implicit peer trust, or remote execution.
7. **Release guard — partial:** `scripts/check_native_command_inventory.py` verifies parity between the handler and this inventory (45 default commands plus 7 peer-preview commands). PR #231 adds `scripts/check_sensitive_command_receipts.py`, which statically checks that the currently identified persistent mutation paths retain receipt-wiring calls. The latter does not prove runtime authorization, receipt persistence success, denial-before-side-effect behavior or automatic classification of every newly added command. Keep issue #120 open until machine-readable capability/policy mappings and per-command negative tests are enforced.

## Required per-command audit fields

For every registered command, complete a row with:

- caller/UI entry point and whether any non-UI IPC caller can invoke it;
- capability identifier and native policy gate;
- data read, data written, data classification and exact user-selected scope;
- filesystem, network, process, OS API and persistence side effects;
- consent surface, consent lifetime, recipient disclosure and revocation semantics;
- cancellation points, timeouts, concurrency limits, input/output bounds and resource budgets;
- failure behaviour (must fail closed before side effects);
- execution receipt/audit event, stable operation ID and secret/content minimisation;
- unit and integration tests, including denial-before-side-effect tests.

## 2026-11-20 destructive local-state confirmation slice

The native IPC commands for `search_cache::clear_local_search_cache`, `history::delete_task_history` and `history::clear_task_history` require a native Yes/No confirmation before reserving a mutation receipt or opening the database for the destructive write. A decline, timeout or closed confirmation channel returns an error without changing local state. The prompts identify the affected UJANI-local records and clarify that original files and installed models are not deleted.

The shared native confirmation helper has unit coverage for explicit approval, denial, channel closure, timeout and cancellation. Static command-security checks enforce confirmation-before-receipt ordering for these three destructive commands, and the manifest records their updated status. This is a targeted native consent improvement; it does not complete the full command-level authorization matrix or replace remaining per-command negative tests.

## Release rule

This inventory is a starting point, **not completion of issue #120**. Do not close the native-command audit or declare Public AI release-ready until all registered and conditional commands have complete mappings, sensitive commands enforce shared native authorization, required receipts are covered, negative tests pass, and CI rejects unreviewed command additions.


## 2026-11-19 consolidated consent hardening — saved-history and cache opt-in

- Saved history enabling requires native Yes/No confirmation before receipt reservation, vault-key access, legacy plaintext migration or settings write; disabling remains immediate.
- Persistent search-cache enabling reads existing state without creating/migrating SQLite, requires native consent on off-to-on transition, rechecks current state inside the write transaction, and denies a concurrent re-enable without consent. The confirmation explains AES-GCM encryption, OS credential-vault custody, retention/storage limits and local-only scope.
- Static command-security checks and regressions verify consent-before-receipt/write order, read-only state inspection, the off-to-on transition and transactional recheck. This is a targeted boundary improvement, not closure of the full native-command authorization audit.

### 2026-11-20 reminder deletion consent

- The native `manage_local_reminders` IPC boundary now validates a Delete identifier before prompting, then requires native Yes/No confirmation for deleting one reminder or clearing all reminders. A decline, timeout or closed confirmation channel fails closed before the blocking storage worker, receipt reservation or database access.
- The reminder centre no longer uses a webview `window.confirm` for clear-all; the native command owns the destructive-action decision, so direct IPC callers receive the same guard.
- Static source-order regressions and a Rust action-classification test cover Delete and ClearAll. This is a targeted destructive-action safeguard, not completion of the full per-command authorization matrix.


## 2026-11-22 external cloud-transfer preflight receipts

- `execute_cloud_ai_task` now reserves local receipt capacity before classification/policy and request validation. If receipt storage is unavailable, it fails closed before native approval or provider dispatch.
- Policy denial/require-review, invalid request or endpoint/model metadata, native non-approval, cloud-budget reservation failure, and approved attempts that never reach the provider dispatch boundary receive a local schema-v3 preflight receipt. It stores task/operation identifiers, the preflight adapter version, bounded outcome/time, fixed empty-payload/outcome digests and Unknown network activity; prompt, API key, model, provider hostname and approval fields are absent.
- The native consent prompt explains the local receipt behavior. Decline/cancel/timeout is normalized to `cancelled` because schema v3 has no distinct Denied outcome.
- Only after `cloud_gateway::execute` crosses its `on_dispatch` callback does the command persist an ExternalProvider receipt with provider hostname/model and one-way prompt/output digests. Raw prompt text and API keys are never persisted.
- The static receipt guard checks the reservation/preflight/consent/budget/dispatch order, and unit tests validate preflight receipt shape and privacy minimisation.

This is a targeted improvement to the external-transfer path, not completion of issue #120. The full per-command authorization matrix, alternate IPC surfaces and platform-level evidence remain open.


## 2026-12-08 command-level audit slice — document workflow and model download

The following entries record the current source behavior on the Public #592 working branch. They are implementation notes, not independent security sign-off.

| Audit field | `execute_document_workflow` | `pull_ollama_model` |
|---|---|---|
| Caller | Registered Tauri IPC command; a trusted-origin renderer is not itself a substitute for handler authorization. | Registered Tauri IPC command; direct invocation still reaches the native handler and must satisfy its preflight. |
| Capability / policy | Requires a fresh task capability snapshot and the registered `document.summarize` operation; a fixed analyse → summarise → optional translate graph is planned against the snapshot before execution. | No model-download capability is currently sufficient to enable the command. `with_verified_model_download_preflight` deliberately fails closed until artifact provenance and Ollama-store preflight are verifiable. |
| Input and scope | User-selected document name/content, local mode, model identifier and optional translation language. Request, content, model and language are validated before task registration. | Model identifier and mode only. Fortress is denied; only Smart mode is otherwise eligible. |
| Side effects | Local task execution through the local engine and loopback Ollama; no generic cloud/peer route is accepted. No arbitrary task graph is executed—the handler constructs the fixed graph itself. | **Currently no download, prompt or receipt reservation occurs:** the verified-download preflight rejects before task registration. If that gate is ever safely enabled, Ollama's daemon would perform registry traffic and mutate its own model store. |
| Consent | User-initiated local document processing; no external transfer consent is expected because cloud/peer modes are rejected. | The conditional download path requires native task-scoped confirmation and cancellation before the Ollama call. The prompt discloses that UJANI cannot independently verify the final digest, exact download size, licence or daemon-managed storage/free-space state. |
| Cancellation / bounds | Registers a managed task, checks cancellation around capability discovery, and runs through the managed-task cancellation/timeout boundary. Request and workflow validators bound accepted inputs. | Conditional path registers before the native prompt, supports cancellation while waiting, and applies a 20-minute task budget. The daemon's downstream abort behavior remains unverified. |
| Failure behavior | Invalid mode/model/document/language, stale/unavailable capability, missing operation, or rejected graph returns before receipt construction and task dispatch. | Fail-closed at verified-download preflight until upstream artifact identity/licence and daemon-store capacity can be independently checked. |
| Receipt / privacy | Uses `local_document_receipt_context` with operation, model, mode, content byte length and language; does not pass filename or document bytes/content hashes to the receipt digest. | Conditional path reserves durable receipt capacity before Ollama mutation and records a metadata-only outcome; network activity and final model version remain Unknown. No download receipt is created while the preflight gate rejects. |
| Automated regression | Sensitive-command guard requires local mode/content validation, task registration, capability snapshot, operation authorization, graph planning, explicit rejection of an unaccepted graph before receipt construction, and managed-task dispatch. | Sensitive-command guard requires fail-closed preflight, mode/model validation, task registration, native consent, cancellation, receipt reservation, Ollama call and outcome receipt in order. A Rust regression separately verifies failed preflight does not start side-effecting work. |

**Remaining acceptance work:** these source-order guards do not replace runtime invocation tests for forged IPC calls, stale/corrupt capability state, consent timeout/cancellation on each supported OS, receipt-store failure, or alternate Tauri entry points. Keep issue #120 open. Do not enable UJANI-managed model downloads until a verifiable model artifact digest/licence/size and the daemon's actual model-store path/free-space preflight are available.


### 2026-12-08 document/PDF/translation receipt-order guard

- Extended `scripts/check_sensitive_command_receipts.py` on the #592 branch to require `local_document_receipt_context` after the relevant local operation capability check and before managed dispatch for `summarize_selected_text`, `process_selected_document`, `process_selected_pdf` and `translate_text_local`.
- The PDF path must complete bounded decode before constructing its metadata-only receipt; receipt creation remains after `pdf.extract_and_summarize` authorization and before managed processing. Translation similarly validates input and model metadata, checks the fresh `translate.text` capability, then creates a receipt containing only operation/model/mode, byte length and target language before local dispatch.
- The existing `document_receipts_do_not_hash_private_content_or_filenames` regression verifies equal-shaped inputs produce the same digest while size/language changes alter the digest. The helper accepts only byte length, not document bytes or filenames.
- This is a static source-order regression guard, not a runtime forged-IPC test or proof of receipt-store durability. Exact-head CI on the new #592 commit is required before counting the guard as validated.


### 2026-12-08 task-history listing maintenance boundary

- Audited `history::list_task_history` on the #592 working branch. When history is disabled, it uses the read-only settings probe and returns without opening/creating the history database or initializing the key.
- When enabled, listing performs legacy-row migration and retention cleanup; these are persistent mutations even though the IPC operation is named “list”. The handler reserves a metadata-only `history.entry.list` receipt before opening the mutating database path, then migrates, prunes expired rows, lists encrypted entries and records only the resulting entry count as output metadata.
- Extended `scripts/check_sensitive_command_receipts.py` to enforce the sequence: read-only disabled-state check → receipt reservation → database open → migration/retention deletion → secure listing/count metadata. This prevents a future refactor from treating the operation as a pure read and moving maintenance ahead of audit reservation.
- This is a source-order regression guard, not proof of SQLite/receipt crash atomicity or runtime invocation authorization. Issue #120 remains open.



### 2026-12-08 cancellation acknowledgement regression

- `cancel_active_task` delegates identifier validation and cancellation state changes to `request_task_cancellation`. It now routes its progress acknowledgement through `acknowledge_accepted_cancellation`, which invokes the event-emission closure only when the cancellation was actually accepted.
- Added Rust regressions proving rejected/unknown cancellation emits zero acknowledgements and accepted cancellation emits exactly one.
- This closes a narrow IPC feedback-integrity gap: the UI cannot be told that an unaccepted cancellation was accepted. It does not prove renderer invocation authorization, event delivery, or cancellation of an OS-level operation; those remain runtime/device validation items under issue #120.


## 2026-12-11 — selected-folder import authorization and receipt order

- Added the internal trusted local task operation `file.import.selected`. This is **not** a new Tauri IPC command and does not change the 45-command inventory count.
- The native `folder_import::process_selected_folder` handler now requires both `file.import.selected` and `file.analyze_text` before showing the native picker. It repeats both checks against a fresh capability snapshot after selection and before the lazy filesystem-read callback.
- The selected-folder flow is routed through the managed task/receipt path so receipt capacity is reserved before the picker and selected-folder read. Receipt input metadata excludes paths, filenames and document bytes.
- Static CI guards require the pre-picker and post-picker operation checks and ensure receipt reservation occurs before the managed future starts. This is source-order regression evidence, not a Tauri runtime authorization proof, filesystem isolation guarantee or installed-device test.
- Tracked in draft PR #615 and Public issue #120. Exact-head full CI is pending; keep the issue open until command-by-command authorization and runtime denial tests are complete.


### 2026-12-11 model-aware selected-folder capability refinement — PR #615

- The initial pre-picker check uses the bounded OS-only selected-folder capability snapshot and requires both `file.import.selected` and `file.analyze_text`. Analysis-only use therefore does not contact or depend on Ollama.
- If the user requested a model, the full bounded capability snapshot is obtained only inside the managed task, after capacity admission and durable receipt reservation. Ollama availability is derived from that same snapshot; there is no second independent health request or contradictory availability result.
- Missing, duplicate or non-Available `ollama.local` evidence never enables summarization. When the runtime is available, `document.summarize` is required before the native picker.
- After folder selection, the same model-aware snapshot strategy runs again. The dedicated import and analysis capabilities are checked again immediately before the lazy no-follow filesystem traversal; summarization is enabled only if the refreshed snapshot still reports exactly one available Ollama runtime.
- The native command accepts no webview-supplied path. The metadata-only receipt intent excludes paths, filenames and document bytes. This remains source/CI evidence, not proof of renderer invocation denial or installed-device behavior.


## 2026-12-12 — updater network checks are user initiated

- Removed the automatic update metadata request from `UpdateNotice` component mount. The component now only subscribes to the explicit `ujani-check-updates` event dispatched by the Updates & releases launcher; the request to the updater feed begins only after that user action.
- Added `scripts/test_updater_manual_only.py`, exercised by the existing Python unittest discovery step in CI, to guard against reintroducing a mount-triggered update check.
- This reduces unsolicited network activity and preserves the local-first expectation. It does **not** complete updater receipt integration: `downloadAndInstall` still uses the frontend updater plugin directly, and there is not yet a native receipt-reservation/metadata-outcome boundary covering update installation and restart outcomes. Keep issue #120 open for that work and for runtime invocation tests.
- No new native IPC command was added; the command inventory count is unchanged.


## 2026-12-12 — history listing worker and receipt-policy integrity

- `history::list_task_history` is now a thin async IPC boundary. SQLite/keyring access, bounded legacy-row migration and retention cleanup execute in `spawn_blocking` via `list_task_history_blocking`, rather than on an async runtime worker.
- The worker retains the existing metadata-only `history.entry.list` receipt before opening the mutating database path; output metadata contains only the resulting entry count.
- The static command-security guard now requires the async-to-blocking-worker delegation and checks the receipt/migration/retention/read order inside the worker. A regression rejects moving the database work back into the async handler.
- The sensitive receipt checker now uses Python AST inspection to reject duplicate literal dictionary keys in its policy configuration, with a self-test for duplicate detection and checker self-consistency.
- These are source and CI regression protections, not proof of cross-platform credential-vault behavior, crash-atomic receipt/database commits, or cancellation of an already-running blocking operation. Issue #120 remains open.


### 2026-12-12 — PDF and local-search cancellation regression guards

- The source-security checker now requires `local_search::find_local_files` to pass through the cancellation-aware selected-folder picker waiter after preflight.
- It also requires `process_selected_pdf` to register the task token before the bounded 30-second decoder wait, passing the token into the off-thread decoder wrapper.
- These are static source-order guards, not evidence of OS-level sandboxing or installed-device cancellation behavior.
