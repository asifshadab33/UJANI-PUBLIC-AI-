# Public AI implementation register — 25 November 2026

This register is an execution aid, not a release claim. It records the next independently reviewable work slices and preserves incomplete work for later foundation integration. Update statuses only with linked evidence and exact commit SHA.

## Evidence labels

- **Implemented**: code exists; no test claim implied.
- **Unit-tested**: relevant focused tests pass locally or in a named workflow.
- **CI-verified**: exact current commit SHA has passing required hosted checks.
- **Integration-verified**: complete cross-component workflow has passed.
- **Device-verified**: installed application has passed on a physical target device.
- **Blocked**: dependency, platform capability, credentials, or independent review is missing.
- **Release-ready**: all applicable gates have evidence; not currently asserted for this product.

## Current baseline

- Default branch: `main`
- Baseline SHA at register creation: `72d6e2d09b41098afa7f5c5344a97ec4b71cf651`
- Product status: pre-alpha / controlled preview.
- Public and Enterprise remain independently buildable and usable. This repository must not require the Enterprise service.
- Worker and Partner remain preview-only; no remote execution is enabled.

## Ordered implementation batches

| Order | Work slice | Existing tracking | Current evidence/status | Acceptance evidence still required |
|---|---|---|---|---|
| P0-1 | Native IPC command-to-capability authorization matrix; deny before side effect | #120 | Partial policy gates and command inventory; universal enforcement not verified | Every registered native command mapped to capability/data scope/side effects; negative tests for filesystem, document, transfer, history, model pull and updater |
| P0-2 | Filesystem selected-root race resistance | #408 | Handle-relative/no-follow design documented; separate TOCTOU audit remains open | Deterministic replacement/symlink/reparse-point tests on Linux, macOS and Windows; prove no outside-root read |
| P0-3 | PDF worker fail-closed behavior and freeze regression | #70 | Recent main commit `af60e5015a760e2fc1c2503acb8c5f41c471364b` deliberately disables PDF operations until isolation is verified | Platform worker containment, cancellation/timeout/cleanup, corrupt/oversized PDF tests, installed-app regression |
| P0-4 | Dependency advisory migration | #73 | Advisory inventory remains; do not suppress advisories without documented reachability/risk | Minimal compatible upgrades, lockfile diff, full Linux/Windows/macOS CI and audit |
| P0-5 | Ollama adapter and model-pull hardening | Existing runtime/security backlog | Loopback-only inference exists; host validation, redirects/proxy behavior, bounded progress, cancellation and timeout need exact tests | Malicious redirect/proxy/local-host tests, pull size/progress caps, cancellation and real-runtime smoke tests |
| P0-6 | History/receipt integrity and privacy lifecycle | Existing history/receipt backlog | AES-GCM history fields and local hash-chain receipt foundations exist | Key rotation/recovery, migration, concurrent init, deletion/export boundaries, cancellation/failure receipt coverage |
| P1-1 | Model Intelligence: discovery, provenance and explicit model choice | Model catalogue work | Publisher/licence provenance exists. A separate v2 producer in `model_inventory_v2.rs` is already wired into `OllamaStatus` alongside the legacy v1 inventory; the v1 builder remains v1. **Do not duplicate the v2 builder.** Remaining gap: prove the emitted v2 descriptor against the exact shared schema and complete the Enterprise typed-ingestion/consumer path | Add shared schema validation of actual producer output and edge-case fixtures; complete Enterprise v2 typed ingestion while preserving v1; cover unknown fields, stale/future evidence, unsupported runtimes, empty inventory, resource mismatch, revocation and explicit model choice before selected-model inference |
| P1-2 | OS-backed local file assistant | #44, #46 | Selected-file/folder primitives exist; full user workflow not verified | OS folder picker, bounded search, preview, cancellation, model-assisted explanation, user approval before modifications |
| P1-3 | Reminders and Personal Intelligence | #83 | Local planner/reminder foundations and agenda tests exist | Persistence/restart, timezone/DST, notifications, consent-based calendar/mail connector and deletion tests |
| P1-4 | Installer and minimum OS matrix | #67 | Unsigned preview artifacts exist in CI; not production signed/device certified | Install/upgrade/uninstall and launch tests on supported OS versions; signing and rollback evidence |
| P2-1 | Screenshot capture and richer media tools | #419 and media roadmap | Not a first-release dependency; current image support is metadata/header inspection | Explicit OS permission, bounded image dimensions/memory, no silent capture |
| P2-2 | Security Watch and optional email alerts | #179, #183 | Not a complete user-facing feature | Local integrity/policy signals, opt-in notification configuration, verified event source and privacy review |
| P2-3 | Android feasibility | Android roadmap | CI compatibility check is not an Android product workflow | Separate scope/UX/security feasibility decision before implementation |

## Execution rules

1. Work in small PRs with one acceptance objective; avoid parallel branches changing the same security boundary.
2. Do not claim PDF processing works while the platform worker isolation check is unavailable; fail closed.
3. Do not treat hardware presence as proof of GPU/NPU runtime compatibility. Unknown stays unknown.
4. Model downloads remain optional and require explicit user choice; display provenance/licence and resource requirements before download.
5. Local model selection must not silently switch to cloud. Any external transfer remains separately consented and data-classification gated.
6. Do not accept model-generated paths, shell commands or arbitrary code as authority.
7. Keep test status separate from exact-head CI, integration, physical-device verification and release readiness.

## Next implementation owner/order

1. Finish P0-1 native authorization and P0-2 filesystem boundary before expanding native file operations.
2. Reproduce and close P0-3 PDF/freeze regressions on supported platforms.
3. Migrate P0-4 dependencies without suppressing unresolved advisories.
4. In parallel where files do not overlap, complete P1-1 real model discovery/selection and P1-3 reminder persistence.
5. Keep the local file-assistant P1-2 workflow scoped to read/preview until write approval is separately enforced.

## Current release decision

**Not release-ready.** No release publication, signing claim, production sandbox claim or Worker/Partner remote execution is authorized by this register.


## Regression hardening — document workflow stage authorization — 21 December 2026

- Current main baseline: `e8aaa76ba2d7bdf355ff208ce5c5c29a22c0d4c0`.
- Source review found that `execute_document_workflow` called the shared local-operation gate only for `document.summarize`, while its fixed workflow also runs `file.analyze_text` and optionally `translate.text`. The sibling `process_selected_document` handler already checked each stage independently.
- The workflow now requires all actually requested stage checks, in execution order, before task planning, receipt reservation or managed dispatch. A denial stops subsequent stage checks.
- The task graph now includes `translate.text` only when a translation language was explicitly requested. This consolidates the intent of stale-base PR #629 with the missing per-stage policy enforcement rather than creating a competing workflow branch.
- Added Rust regressions for exact stage order, early stop on denial, and translation-node inclusion only when requested.
- Extended `scripts/check_native_ipc_sensitive_boundaries.py` to require the per-stage policy helper and conditional graph shape; added checker regressions for missing stage gates and late authorization.
- Branch: `hardening/document-workflow-stage-policy-20261221`.
- Source commit: `52d4cbb40dbb9d3ad6e10ac3d31de660e53b44f8`; source-order checker commits: `f5fa69505b5413a43f67ee20fadd3812d8f4b262`, `401d5a778b52147bcdbdc3cf0baa01a36831f693`; checker regression tests: `25c407df32ec1ed5a8b2fa90b21a7e4e483b77dd`.
- No local Rust/Python test run is claimed. Exact-head hosted CI and independent review are required. This remains a narrow command-specific authorization correction; issue #120's full native-command capability/consent/scope/receipt audit remains open.

- Latest follow-up verification correction: the source-order guard is now invoked exactly once from the CI entry point, and the Python checker source has been corrected to use actual newline formatting. Latest checker commit: `759cd820fb00caceae031b24b2d8606ee5549fb1`. Exact-head hosted checks are pending; no local Rust/Python execution is claimed.

- CI follow-up: exact-head core validation exposed an outdated security-map expectation that `execute_document_workflow` call `require_local_operation` directly. The workflow now correctly uses the shared per-stage wrapper, so the security-map checker and its tests were updated to require that wrapper to delegate each stage to `require_local_operation`. This was a checker mismatch, not a runtime test failure; the latest checker and test commits are `adbb4433660acb0605909f9cb355f6bbf951b874` and `ea22b11303fa4b2558b573aad94bd39f3af80e1e`. The corrected exact-head CI must rerun before claiming green status.

- Subsequent exact-head CI on the consolidated document-workflow branch identified one additional stale guard in `scripts/check_sensitive_command_receipts.py`: it still required the removed direct `document.summarize` call. Updated the policy marker and ordered-marker sequence to require `require_document_workflow_operations` and the conditional `document_workflow_task_graph` before planning. Checker correction commit: `a0473d42a94503c86fd7756552077474ebaff117`.
- The correction commit has no associated workflow runs or combined status yet through the connected GitHub interface; prior failing CI belongs to the preceding exact SHA and cannot be reused. The branch is not verified until the corrected exact-head CI executes and passes.


## Selected-folder receipt-shape hardening — 21 December 2026

- Current mainline candidate branch: `hardening/folder-import-receipt-shape-mainline2-20261221`. The earlier #642/#645 branches were superseded to preserve the later document-stage authorization merge; their CI results are not carried forward.
- Selected-folder import still reserves durable receipt capacity before the native picker and file reads. Once the bounded selection is collected, it appends late-bound operational metadata to the reserved receipt context before analysis begins.
- The receipt binds selected mode/model, file count, skipped-file count and per-file byte lengths. It excludes filenames, filesystem paths and document contents. A domain-separated, length-prefixed digest extension preserves the prior digest when no late-bound fields are appended.
- Regression coverage verifies equal receipt inputs for different private names/content with the same operational shape, different digests when operational shape changes, preservation of the legacy digest when no late-bound fields are appended, and production append ordering after collection but before processing.
- Exact-head CI on this mainline candidate is pending; no predecessor checks are counted as evidence. This does not make the local receipt ledger tamper-proof or independently anchored.
