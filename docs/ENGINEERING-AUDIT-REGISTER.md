# UJANI Engineering Audit & Implementation Register

**Canonical cross-project register**  
**Last reconciled:** 8 December 2026  
**Canonical location:** `UJANI-PUBLIC-AI-/docs/ENGINEERING-AUDIT-REGISTER.md`  
**Companion:** UJANI Enterprise AI `docs/ENGINEERING-AUDIT-REGISTER.md` points here and records Enterprise-specific evidence locally.

> This is a living engineering control document, not a marketing roadmap or production-readiness claim. Update it whenever a requirement, finding, implementation, PR, test result, or release gate changes. Preserve historical evidence; do not silently convert a proposal, mock, static check, or merged PR into a completed feature.

## 1. Status vocabulary

| Status | Meaning |
|---|---|
| **Agreed / planned** | Product requirement or architecture decision accepted; code may not exist. |
| **Not started** | No implementation evidence found. |
| **In progress** | A scoped implementation or PR exists but is not merged/complete. |
| **Implemented** | Relevant code is present; this alone does not imply tests passed. |
| **CI-verified** | Named checks passed for the exact recorded commit. |
| **Integration-verified** | End-to-end component workflow passed with evidence. |
| **Device-verified** | Tested on a real supported device/package; record OS, build and checksum. |
| **Blocked** | A dependency, provider, platform capability, review or test environment is missing. |
| **Deferred** | Explicitly postponed by product decision. |
| **Release-ready** | Every applicable security, integration, platform and operational gate has evidence. Not currently asserted for either app. |

Use compound labels when appropriate, e.g. **Implemented; CI-verified; integration not verified**. A green workflow is not proof of a feature's end-to-end operation.

## 2. Product decisions agreed across chats

| Topic | Agreed decision / constraint | Audit consequence |
|---|---|---|
| UJANI purpose | Free-to-distribute/open-source AI software that lets ordinary people and organisations use existing local/office compute, reducing unnecessary dependence on central AI data centres. | Do not turn the core into a UJANI-hosted inference subscription/service. |
| Public vs Enterprise | Public is a lightweight personal-device app; Enterprise is broad, organisation-controlled and customer-hosted/self-managed. | Keep the products separately usable; Enterprise control plane is not a Public runtime dependency. |
| Default execution | **Local-first**. Model selection should be automatic by default, while setup should explain available model choices, task fit, size, RAM/hardware, platform and licence. | Do not hard-code a fixed local/cloud percentage. |
| External assistance | Public cloud assistance requires explicit task-scoped user consent and recipient/data disclosure. | No silent upload or implicit fallback. |
| Enterprise participation | Device owner consent AND administrator approval are required for the exact workload/device. | Registration is not consent, trust, online status or schedulability. |
| Remote execution | Keep worker execution disabled until identity, consent, replay protection, transactional leases, protected keys, OS isolation, cancellation, receipts, recovery and independent review are proven. | No dispatch/remote execution based only on policy primitives or signatures. |
| Collective Defence | Optional and secondary; separate organisation and individual opt-in. | No live sensor/ingestion/automated containment until durable consent and authenticated service are ready. |
| OS features | Reuse OS search, user-approved links/apps and existing antivirus/firewall rather than reinventing them. Warn if protection is absent/outdated; do not build a bundled antivirus/quarantine product. | Avoid expanding Public into a heavy endpoint security suite. |
| Public runtime | Ollama is the only confirmed production local inference adapter in the audited baseline; user installs and manages it separately. | Do not imply generic runtime/model discovery or bundled models exist. |
| Model downloads | In-app model pulls stay disabled until artifact digest, licence, size, storage and provenance verification are complete. | Manual Ollama installation is not equivalent to a UJANI model manager. |
| Self-modification | Optional and strictly admin-controlled, especially Enterprise. | No autonomous code update/evolution or self-modification without explicit approval and integrity checks. |
| Testing/release | Production through evidence, not optimism. Human testing only after both apps meet the agreed self-audit threshold of 7/10. | Static review scores do not substitute for tests; do not declare release-ready from scores. |
| Scope deferred | VerifyAI/VERFIAI integration is cancelled/deferred for now. | Do not create integration work unless explicitly reopened. |

## 3. Public AI feature audit

Repository: [asifshadab33/UJANI-PUBLIC-AI-](https://github.com/asifshadab33/UJANI-PUBLIC-AI-)

| Feature / requirement | Current evidence and status | Remaining work / acceptance |
|---|---|---|
| Local-first desktop shell (Tauri 2, Rust, React) | **Implemented; CI evidence exists.** App is a prototype, not yet release-ready. | Installed-package startup, responsiveness, crash/recovery and cross-platform evidence. |
| Local model inference | **Implemented, provider-limited.** Ollama loopback adapter is the confirmed production adapter; Ollama is separately installed. | Provider health, timeout/cancellation, model compatibility, clear setup and error recovery. |
| Automatic model choice / model catalogue | **Partial.** Catalogue and RAM guidance exist but are not certified; generic adapter/discovery is not a production provider. | Verified hardware-aware recommendations, task/size/RAM/licence metadata and safe opt-in install only after artifact verification. |
| Local/cloud execution modes | **Partial.** Local-first routing and cloud consent foundations exist. Fortress is not OS network isolation; Worker/Partner remote execution is unavailable/preview-only. | Accurate capability labels; no mode may claim isolation or remote execution without enforcement and evidence. |
| Local file/folder search | **Implemented with bounded scope.** Selected-folder tools; search is bounded (approximately 5,000 entries, up to 250 results in audited implementation). | Permission scope, cancellation, large-tree responsiveness, platform regression. |
| Duplicate/large/recent file tools | **Implemented as bounded local previews/metadata.** | Safe actions, clear previews and regression coverage; no destructive action without confirmation. |
| PDF text extraction | **Partial / release-blocked by platform isolation and installed-app evidence.** Worker and cancellation foundations exist; input/output bounds and Linux seccomp boundary are documented. | Issue #70: installed-package B-01–B-10 and D-01–D-07 matrix, supported-platform isolation proof, UI freeze/navigation/recovery. Windows/macOS isolation remains unavailable or unverified. |
| OCR, image understanding, screenshot-to-chat | **Not implemented.** Existing image inspector is metadata-only. | Tracked separately in #419; do not conflate with PDF or metadata tools. |
| Email writing | **Writing-only capability.** No confirmed Outlook/Gmail account integration or send/receive. | Provider consent, scoped account access, safe send confirmation and security audit before integration. |
| Reminders/planner | **Partial.** Encrypted local reminder CRUD exists; no background scheduler, OS notification delivery, recurrence or calendar integration. | User-visible scheduling/notification integration with opt-in, cancellation and platform tests. |
| External integrations directory | **Implemented as curated links/handoff**, not live APIs. | Keep external handoff explicit; provider-specific APIs require separate scoped consent and tests. |
| Local history encryption | **Implemented with caveats.** Prompt/output fields encrypted when OS vault is available; metadata remains plaintext and recording is off by default. | Vault/platform failure tests, migration and privacy review; local hash-chain is not independent anti-rollback proof. |
| Native IPC authorization and receipts | **In progress; high-priority blocker #120.** Security map and static parity guards exist, but not every sensitive handler has a shared runtime gate and denial-before-side-effect tests. | Complete command-to-capability matrix, ordered authorization gates, negative tests, complete receipts and CI enforcement. |
| Updater trust | **Hardening merged** (#509); release signing/publishing not established. | Exact release pipeline and signed artifact verification; do not publish without release gates. |
| Security Watch notifications | **Partial contract only** (#493). No email transport, destination verification, queue/retry or delivery UI. | Implement only after privacy, provider and delivery threat review. |
| Antivirus/firewall | **Not a built-in product feature by design.** | Detect/warn where supported; rely on OS/customer-selected security tools. |

## 4. Enterprise AI feature audit

Repository: [asifshadab33/UJANI-ENTERPRISE-AI](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI)

**Overall state: pre-alpha policy, persistence and operator-console prototype. Not a deployed fleet manager, production scheduler, endpoint agent or security product.**

| Feature / requirement | Current evidence and status | Remaining work / acceptance |
|---|---|---|
| Device enrollment, signed identity, rotation and revocation | **Policy/persistence foundations implemented**; tracked by #20. | Production agent/identity integration, protected key lifecycle, device loss/recovery, tenant binding and revocation drill. |
| Device owner + administrator consent | **Policy and persistence primitives exist; incomplete service boundary.** | Authenticated consent API, durable authority, revocation propagation, exact device/principal/workload binding and race tests. |
| Authenticated service / tenant RBAC | **Service-core and PostgreSQL migration foundations exist; production host missing.** #353 and #90 remain open. | Customer-hosted HTTPS/OIDC service, server-derived tenant/role, bounded service-owned transactions, durable tenant repository/audit sink and adversarial pool reuse/cancellation/forged-tenant tests. |
| Telemetry and capacity admission | **Bounded authenticated telemetry/admission primitives implemented.** #412 merged. Signed assertions do not prove physical sensor truth. | Live agent, freshness/provenance, real resource enforcement and end-to-end tenant/service integration. |
| Reservation ledger / lease control | **Durable local primitives and authenticated lease-control foundations exist.** | One authoritative transactional replay/telemetry/lease/audit path, real host integration, concurrency/recovery tests and end-to-end device lifecycle. |
| Protected key custody | **OS credential-manager adapter foundations exist** (Windows Credential Manager, macOS Keychain, Linux Secret Service). #376; #416 docs. | Production host wiring, ACL/headless Linux and real OS-store validation, key provisioning/rotation/recovery; not TPM/HSM/KMS or non-exportable key proof. |
| Independent rollback anchor | **Design only; #356 open.** Existing snapshot anchor is not the independent Collective Defence consent audit anchor. | Separately administered monotonic compare-and-append provider, verified receipts, rollback/fork/outage/recovery tests. #353 authenticated service boundary comes first. |
| Operator console | **Read-only UI and transport-independent service core exist; demo/synthetic data only.** | OIDC, authenticated HTTPS listener, durable repository/audit backend and live data integration. |
| OS workload isolation | **Not implemented as production enforcement.** Admission policy checks are not an OS sandbox. | Platform-enforced CPU/memory/time/storage/network/filesystem limits, escape and stress review. |
| Remote worker execution | **Not implemented; explicitly disabled.** | Do not enable until all trust, consent, replay, lease, isolation, cancellation, result-verification and independent-review gates pass. |
| Collective Defence | **Event/policy/reference-memory foundations only.** No production durable consent DB, authenticated ingestion, sensor or independent anchor. | Durable dual consent, revocation, authenticated event ingestion, privacy and false-positive review. Keep disabled. |
| Security integrations | **Read-only connector prototypes** for Suricata/Zeek/Malcolm/OPNsense/MISP; no production authenticated transport or unified live event pipeline. | Customer-selected connectors, least privilege, durable event handling, provenance and read-only first. |
| Model/resource matching | **Advisory policy foundations only.** Existing schema-version mismatch was identified in prior register. | Typed v2 compatibility while preserving v1, provenance/freshness and authenticated inventory; no implicit install/reserve/dispatch. |

## 5. PR and issue register — what each item represents

The descriptions below are deliberately scoped to the actual change. A PR may deliver only a guard, test, document or contract—not the whole feature. Statuses reflect the last reconciled evidence available on 3 December 2026; refresh GitHub state before relying on them for a merge/release decision.

### Public AI — merged PRs

| PR | What it represents | Result / feature boundary |
|---|---|---|
| [#489](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/489) | Prevent cancelled local searches from persisting cache results. | Narrow cancellation/cache correctness fix; not full search reliability proof. |
| [#496](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/496) | First-run Quick Start and offline help. | Documentation/onboarding; does not add runtime features. |
| [#506](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/506) | Suppress stale installed-model claims when Ollama is unavailable. | Runtime-state correctness; not generic model discovery. |
| [#507](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/507) | IPv6 loopback validation correction in cloud endpoint policy. | Endpoint-validation fix; not general network authorization completion. |
| [#508](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/508) | Read-only security-store access does not create a DB on first read and rejects symlink DB paths. | Storage hardening slice; not complete IPC authorization. |
| [#509](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/509) | Re-validate generated Tauri updater config after public-key injection; fail on empty key or disabled signature verification/artifacts. | Updater packaging trust guard; not signed release publication. |
| [#510](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/510) | Correct `list_task_history` IPC policy from ReadOnly to LocalMutation; retain read-only classification for history settings. | Merged 3 Dec 2026 as `7694916bed3b60f41e1320a6c17ebee76a686004`. Exact-head UJANI CI, IPC manifest parity, security watch, Android compatibility, CodeQL and installer-size audit passed; unsigned preview installer workflow was skipped by policy. Does not complete #120. |

### Public AI — open/incomplete PRs and tracked issues

| Item | What it represents | Status / do not overclaim |
|---|---|---|
| [#120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) | Complete native-command capability, consent, side-effect and receipt audit. | Open P1 blocker. Static map/parity and individual fixes are not full runtime authorization coverage. |
| [#70](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/70) | PDF worker, navigation, UI freeze and recovery reliability. | Open. Installed package matrix not run; Windows/macOS isolation is unverified/unavailable. |
| [#73](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/73) | RustSec reverse-dependency diagnostics and dependency remediation tracking. | Open. Diagnostics PR is not a dependency fix; warnings remain in the lockfile. |
| [#183](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/183), [PR #493](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/493) | Optional Security Watch email notification. PR adds privacy-minimised metadata DTO/serialization tests only. | No transport, destination verification, queue/retry, provider or delivery UI. |
| [#419](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/419) | Screenshot capture and screenshot-to-chat capability. | Not implemented; image inspector is metadata-only. |
| [PR #488](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/488) | Native-command security map/documentation. | Documentation/inventory; not runtime authorization. |
| [PR #491](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/491) | Static policy-classification regression tests. | Static classification guard; not handler-level denial-before-side-effect proof. |
| [PR #486](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/486) | Ordered-marker guard for cloud budget approval before persistent writes. | Narrow static regression guard; not complete #120. |
| [PR #497](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/497) | Test that history receipts exclude prompt/output content. | Test-only privacy guard; not receipt-ledger tamper resistance or full authorization. |
| [PR #494](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/494) | Draft RustSec reverse-dependency diagnostics in CI. | Diagnostics only; 6 ahead / 46 behind current main; superseded by fresh consolidated PR #512. Keep open only until #512 passes, then close as superseded. |
| [PR #512](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/512) | Consolidate #73/#494 into a reusable lockfile-aware RustSec diagnostic script and one CI integration. | New current-main PR; no dependency changes or advisory suppression. Exact-head CI not yet reported at last check. |
| [PR #498](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/498) | Generate CycloneDX SBOM evidence for Public Rust core, desktop Rust workspace and frontend dependencies. | Supply-chain inventory workflow/artifacts; not a runtime feature or vulnerability remediation. |
| [PR #501](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/501) | Documentation-only sequenced engineering batches and release holds. | Planning register; does not implement application behavior. |
| [PR #511](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/511) | This cross-chat Engineering Audit & Implementation Register. | Documentation-only; exact-head CI pending at last check. |
| [PR #493](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/493) | Notification metadata contract. | Foundation only; see #183. |
| [PR #484](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/484) | Local preflight receipt work. | Stale/unmerged branch noted in prior audit; compare against current main before reuse. |
| [PR #487](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/487) | History read-only work. | Stale/unmerged; overlaps native-command security work. |
| [PR #485](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/485) | Dependabot bump of `@types/react` 19.3.0 to 19.3.1. | Dependency update only; refresh state and exact CI before merge. |

### Enterprise AI — merged PRs

| PR | What it represents | Result / feature boundary |
|---|---|---|
| [#364](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/364) | PostgreSQL tenant-context rollback/switching and connection reuse regression coverage. | Database isolation test slice; does not authenticate HTTP callers. |
| [#376](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/376) | OS credential-manager adapter for Windows/macOS/Linux with key separation, zeroization and locking. | Adapter foundation; not production host integration or TPM/HSM/KMS. |
| [#383](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/383) | Consent audit rollback-anchor architecture decision record. | Design only; no independent provider or anchor transaction. |
| [#384](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/384) | Proposed customer-hosted Axum/OIDC host architecture. | ADR only; not a working authenticated service. |
| [#385](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/385) | Least-privileged PostgreSQL service/runtime role migration and enforcement. | Database-role hardening; not server-side principal authentication. |
| [#412](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/412) | Bounded telemetry ingress. | Merged telemetry-ingress slice; not a live endpoint agent/fleet service. |
| [#415](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/415) | Key-retirement failure regression and tombstone-before-delete behavior. | Key lifecycle safety fix; not a complete production key-management service. |
| [#416](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/416) | Correct OS key-custody documentation and independent security-review gates. | Documentation/gate correction; not provider integration. |
| [#390](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/390) | Add domain-separated cache-partition key material, monotonic freshness contract, infrastructure profile definitions, component provenance validation and evidence-based host preflight contracts. | Merged 3 Dec 2026 as `dca5be15538777ff5fc775b81a5f35793819a9dd`. Pure policy/data contracts and tests only; not a live cache, installer, infrastructure scanner or privileged remediation engine. |
| [#392](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/392) | Add administrator/operator help guide and offline Help & Support panel/navigation. | Merged 3 Dec 2026 as `3b6c0502df99b46646d74a3dab66821c8469a1e2`. Help/onboarding only; no live backend integration. |
| [#397](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/397) | Update Dependabot CodeQL Actions group in the CodeQL workflow. | Merged 3 Dec 2026 as `c5731430ab8758b966cac056e12420f9277bbe11`; exact-head Enterprise CI, RustSec, CodeQL and security-watch checks passed. |
| [#407](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/407) | Document the non-duplicating P0/P1 sequence for #353/#356 and first service-backed operator-console milestone. | Merged 3 Dec 2026 as `bf4b8f7574939ca75919129fbb59d7322921b95b`. Planning documentation only; no service implementation. |

### Enterprise AI — open/incomplete PRs and tracked issues

| Item | What it represents | Status / do not overclaim |
|---|---|---|
| [#20](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/20) | Trusted device, key lifecycle, lease and execution lifecycle. | Foundations exist; complete trusted device/lease lifecycle and remote execution are not proven. |
| [#90](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/90) | Authenticated customer-hosted control-plane HTTP service. | No production listener/IdP integration. |
| [#353](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/353) | Bind tenant DB context to authenticated server identity. | Open. Migration and SQL tests are not HTTP caller authentication; requires OIDC host, service-owned transaction and adversarial tests. |
| [#356](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/356) | Independent monotonic anchor for consent audit checkpoints. | Open. ADR is design only; external anchor provider and rollback/recovery tests absent. |
| [#414](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/414) | Enterprise Rust dependency remediation coordination. | Open; lockfile includes unmaintained/yanked dependency findings; no suppression/manual lockfile edit. |
| [#390](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/390) | Infrastructure profile/cache contract work. | Previously observed branch divergence; reconcile before reuse/merge. |
| [#392](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/392) | Help guide/navigation link. | Documentation-only. |
| [#394](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/394) | SBOM workflow. | Supply-chain evidence workflow; not application feature. |
| [#396](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/396) | Documentation plan. | Plan only. |
| [#397](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/397) | CodeQL workflow. | Security scanning workflow; not proof all findings resolved. |
| [#399](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/399) | Draft AES-GCM migration attempt. | Previously observed stale/diverged; do not merge without fresh base/diff/security review. |
| [#407](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/407) | Documentation plan. | Plan only; verify current PR state before reuse. |

**Open-PR inventory baseline — 3 December 2026:** GitHub search returned 14 open Public AI PRs and 6 open Enterprise AI PRs after the Enterprise merges recorded in the change log. The tables above describe every PR returned by that query, including the register PRs #511 and #417. This is a current open-PR snapshot, not a catalogue of all historical closed/merged PRs. For each open PR, still refresh exact head, changed-file list, base divergence, checks and review state before merge; do not infer mergeability from this table.

## 5.1 Open-PR branch and diff reconciliation snapshot — 3 December 2026

GitHub compare results below compare each PR head to the repository's current `main`, not necessarily to the PR's selected base branch. This distinction matters for stacked PRs. "Ahead/behind" counts are relative to current main; a PR targeting a feature/security branch must not be retargeted or merged until its dependency chain is understood.

### Public AI

| PR | PR base branch | Head vs current main | Unique diff vs current main | Reconciliation note |
|---|---|---:|---|---|
| #73 | `main` | 3 ahead / 7 behind | `.github/workflows/ci.yml`, `scripts/report_rustsec_reverse_dependencies.sh` | Superseded by #512, which adds lockfile-vs-resolved-graph distinction on a fresh main branch. |
| #485 | `main` | 2 ahead / 7 behind | `apps/desktop/package.json`, `package-lock.json` | React type-package update; refresh dependency checks and current-main diff. |
| #497 | `security/curve25519-dalek-5.1.0-20261130` | 5 ahead / 7 behind | `history.rs`, `scripts/check_sensitive_command_receipts.py` | Stacked on dependency/security branch; do not merge directly to main until base dependency chain is reconciled. |
| #486 | `main` | 4 ahead / 7 behind | `docs/native-command-security-map.json`, `scripts/check_sensitive_command_receipts.py` | Static ordered-marker guard only; refresh/rebase and keep distinct from runtime #120 completion. |
| #493 | `main` | 8 ahead / 7 behind | `lib.rs`, `security_notifications.rs` | Contains runtime metadata contract code; exact tests/review needed; no transport is implemented. |
| #491 | `main` | 2 ahead / 7 behind | `scripts/test_native_ipc_policy_classes.py` | Static policy-classification regression only. |
| #488 | `main` | 2 ahead / 7 behind | `docs/IPC_AUTHORIZATION_RUNTIME_AUDIT.md` | Audit-gate documentation only. |
| #498 | `main` | 16 ahead / 7 behind | `.github/workflows/sbom.yml` | SBOM workflow only; larger branch history, refresh exact CI before merge. |
| #501 | `main` | 2 ahead / 7 behind | `docs/ENGINEERING-BATCH-PLAN-2026-11-30.md` | Documentation-only batch plan. |
| #487 | `security/curve25519-dalek-5.1.0-20261130` | 8 ahead / 46 behind | `ci.yml`, `history.rs`, security map, receipt checker | Stacked and substantially behind main; reconcile with #510 before any reuse. It must not be treated as an independent new implementation of the history classification fix. |
| #484 | `main` | 8 ahead / 50 behind | `lib.rs`, security map and related check scripts | Stale/behind; review unique diff and rebase only after checking overlap with #120 and other receipt work. |
| #494 | `main` | 6 ahead / 46 behind | `.github/workflows/ci.yml` | Draft diagnostic workflow, superseded by #512; close only after #512 passes. |
| #512 | `main` | 2 ahead / 0 behind | `.github/workflows/ci.yml`, `scripts/report_rustsec_reverse_dependencies.sh` | Fresh consolidated diagnostics PR; exact-head checks pending. |
| #511 | `main` | 2 ahead / 0 behind | `docs/ENGINEERING-AUDIT-REGISTER.md` | Canonical register PR; updated with the open-PR inventory. Exact-head checks still required. |

### Enterprise AI

| PR | PR base branch | Head vs current main | Unique diff vs current main | Reconciliation note |
|---|---|---:|---|---|
| #390 | `main` | 27 ahead / 5 behind | `cache_partition.rs`, `infrastructure_preflight.rs`, `infrastructure_profiles.rs`, policy `lib.rs` | Runtime policy contracts; review compatibility and exact-head checks before merge. |
| #396 | `security/curve25519-dalek-5.1.0-20261130` | 7 ahead / 9 behind | `docs/ENGINEERING-BATCH-PLAN-2026-11-30.md` | PR targets a dependency/security branch, not main. Current-main delta is docs only; #407 supersedes its sequence. Keep as historical/possibly superseded until owner decides to close. |
| #397 | `main` | 2 ahead / 5 behind | `.github/workflows/codeql.yml` | Dependabot CodeQL Actions workflow dependency update. |
| #394 | `security/curve25519-dalek-5.1.0-20261130` | 19 ahead / 9 behind | `.github/workflows/sbom.yml` | SBOM workflow; stacked on dependency/security branch, not a direct main merge. |
| #392 | `main` | 4 ahead / 5 behind | `README.md`, operator-console `index.html`, help guide | Help/onboarding UI and docs; confirm exact-head CI and avoid implying live backend integration. |
| #407 | `main` | 2 ahead / 5 behind | `docs/ENTERPRISE-P0-P1-IMPLEMENTATION-PLAN.md` | Documentation-only sequencing plan. |
| #399 | `main` | 3 ahead / 69 behind | `Cargo.lock`, policy `Cargo.toml`, `os_keyring_integrity_provider.rs` | AES-GCM 0.10.3→0.11.1 dependency migration; substantially stale and not mergeable. Rebase/compatibility and cross-platform validation required. |
| #417 | `main` | 1 ahead / 4 behind | `docs/ENGINEERING-AUDIT-REGISTER.md` | Stale-base pointer PR; superseded by #418. |
| #418 | `main` | 1 ahead / 0 behind | `docs/ENGINEERING-AUDIT-REGISTER.md` | Fresh-main pointer PR; CI pending; merge after Public #511. |
| #419 | `main` | 1 ahead / 0 behind | `.github/workflows/sbom.yml` | Fresh-main SBOM workflow; both push-triggered SBOM generation and PR CI must pass; inspect artifact/checksum evidence. |

**Branch safety rule:** A GitHub `mergeable=true` flag is not a substitute for current-main comparison, dependency-base understanding, exact-head CI and file-overlap review. Never retarget stacked PRs blindly. Where two branches touch the same security files, serialize reconciliation and retain the narrowest unique diff. Do not delete branches as a cleanup method.

## 6. Current priority batches

| Batch | Public AI | Enterprise AI | Gate |
|---|---|---|---|
| A — authorization/trust | #120: command-by-command map, runtime gates, denial-before-side-effect tests, receipt coverage. | #353/#90: authenticated tenant host boundary and DB transaction binding. | No new privileged actions or remote execution until tests prove the boundary. |
| B — reliability/runtime | #70: PDF worker limits, cancellation, navigation/freeze/recovery and installed-package matrix. | #20: device/lease lifecycle reliability and failure recovery. | Platform/integration evidence; no false PASS. |
| C — dependencies/supply chain | #73: GTK/Tauri, PDF extraction, keyring and RustSec reverse-dependency migration. | #414: keyring/zbus and other lockfile warning remediation. | No blanket advisory ignores or hand-edited lockfiles; cross-platform tests. |
| D — operator/feature integration | Keep model pulls, OCR/vision, notifications and external account connectors behind explicit gates. | Operator console live service integration only after #353; consent anchor #356 after service boundary; resource/model inventory provenance. | No demo data presented as live; no external action without scoped consent. |
| E — release governance | Verify branch protection, signing, installer/recovery and user-facing limitations. | Customer-hosted deployment, key custody, incident/recovery and independent review. | No human testing/release readiness declaration until both apps meet agreed evidence threshold. |

## 7. Dependency and release blockers

### Public dependency warnings

Prior current-main lockfile audits found these RustSec warning paths in `apps/desktop/src-tauri/Cargo.lock`: `glib 0.18.5`, `proc-macro-error 1.0.4`, `ttf-parser 0.25.1`, `zbus_names 3.0.0`, `zvariant 4.2.0`, `zvariant_derive 4.2.0`, and `chrono 0.4.45`. Tauri/GTK, PDF extractor and keyring dependency families need coordinated, compatible migrations. The #73 diagnostics do not fix them. Refresh the exact lockfile and audit output before making a migration PR.

### Enterprise dependency warnings

Prior current-main lockfile audit found `zbus_names 3.0.0`, `zvariant 4.2.0`, `zvariant_derive 4.2.0`, and yanked `pin-project-lite 0.2.18` in the Enterprise root Cargo.lock. Refresh current dependency paths and RustSec output. Avoid suppressions and direct lockfile edits.

### Governance and evidence

- Main branch protection was previously reported disabled. Re-check repository settings; do not change settings without explicit approval.
- Do not access signing secrets or publish releases as part of ordinary CI repair.
- Record exact SHA, workflow/job URL, platform, test type and outcome.
- Label hosted CI separately from installed-device testing and production integration.
- No test score is a substitute for the actual acceptance criteria.

## 8. Cross-chat operating procedure

For every new development session:

1. Refresh both `main` SHAs, open issues, all open PRs, exact PR heads, merge status and workflow runs.
2. Read this register before proposing or implementing work. Search for existing code, issue, PR, branch and tests first.
3. Map the requested feature to its existing requirement row and issue/PR. If it already exists, continue/reconcile it instead of creating a duplicate.
4. Record the exact scope of a PR: runtime code, policy, test, docs, CI, schema, migration or prototype. State what it does **not** implement.
5. Work in small isolated batches. Avoid parallel edits to overlapping files; serialize overlapping native IPC/security work.
6. Rebase/compare stale branches against current main and inspect full changed-file diffs before reuse. Never delete branches as a cleanup shortcut.
7. Require exact-head checks and review for security-sensitive merges. Merge only after required checks pass and no unresolved blocker remains.
8. After merge, update this register with PR URL, commit SHA, checks, remaining gaps and the next acceptance test.
9. If blocked by unavailable infrastructure, document the missing provider/environment and safe preparatory work. Do not fake the missing production component.
10. Keep remote execution, Collective Defence actions, self-modification and other gated capabilities disabled until their documented gates pass.

## 9. Change log

| Date | Change |
|---|---|
| 2026-12-03 | Initial consolidated cross-chat register created from prior audits, current repository documentation and issue/PR evidence. |
| 2026-12-03 | Open-PR inventory refreshed: 13 Public AI and 8 Enterprise AI open PRs; table descriptions corrected/expanded to cover all currently open PRs. |
| 2026-12-03 | Compared all 21 open PR heads to current main; recorded ahead/behind counts, unique diffs and stacked-base warnings in §5.1. |
| 2026-12-03 | Opened Public PR #512 from current main to consolidate the overlapping #73/#494 RustSec diagnostic workflows; both older PRs marked superseded pending #512 CI. |
| 2026-12-03 | Opened Enterprise PR #418 from current main to replace stale-base pointer PR #417; merge is gated on Public #511. |
| 2026-12-03 | Opened Enterprise PR #419 from current main to consolidate the SBOM workflow from stacked PR #394; exact SBOM artifact validation required before merge. |
| 2026-12-03 | Public PR #510 merged at `7694916bed3b60f41e1320a6c17ebee76a686004`; corrected history-list IPC policy classification. Exact-head CI and named security/compatibility checks passed; unsigned preview installer job skipped by policy. |
| 2026-12-03 | Enterprise PR #390 merged at `dca5be15538777ff5fc775b81a5f35793819a9dd`; added pure cache-partition/freshness and Infrastructure Shield profile/preflight contracts. |
| 2026-12-03 | Enterprise PR #392 merged at `3b6c0502df99b46646d74a3dab66821c8469a1e2`; added operator help guide and offline help navigation. |
| 2026-12-03 | Enterprise PR #407 merged at `bf4b8f7574939ca75919129fbb59d7322921b95b`; documented P0/P1 sequencing only. |
| 2026-12-03 | Enterprise PR #397 merged at `c5731430ab8758b966cac056e12420f9277bbe11`; updated CodeQL Actions dependencies. Exact-head CI, RustSec, CodeQL and security-watch checks passed. |

## 10. Next reconciliation items

- Enumerate every open and historical PR in both repositories; reconcile exact state, changed files, base/head divergence, overlap and duplicates.
- Refresh current main SHAs and dependency audit output for both repos.
- Update each feature row when new code is merged or an acceptance test is evidenced.
- Add links to relevant code paths and exact test/workflow evidence for the remaining high-priority rows.


---

## 11. Authoritative current-state reconciliation — 4 December 2026

This section supersedes earlier open-PR counts and check-status snapshots in §§5–5.1 and the older "Next reconciliation items" list. Historical rows remain as an audit trail; do not use them as current state without refreshing GitHub.

### 11.1 Repository baselines

| Repository | Current main SHA at refresh | Open PRs at refresh | Current CI evidence |
|---|---|---:|---|
| Public AI | `e32ba2c8d9bf5fb1fee8926007bff92fd6fffcf5` | 12 | Linux and macOS native tests passed; Windows native test still running. Rust lint/tests, dependency audits, CodeQL, TypeScript build and IPC manifest parity passed. |
| Enterprise AI | `184559f4b9fdad57eaea7904996cf4d9d0d854bb` | 3 | Ubuntu/Windows/macOS policy tests, PostgreSQL 16/17 tenant-isolation tests, RustSec, Rust CodeQL and CycloneDX SBOM passed. |

CI results are GitHub-hosted automation, not installed-device, customer deployment, IdP, production key-custody or live-fleet evidence.

### 11.2 Latest merged Public work

| PR | Change | Status / scope boundary |
|---|---|---|
| [#511](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/511) | Created the canonical cross-chat engineering register. | Merged; register is maintained at `docs/ENGINEERING-AUDIT-REGISTER.md`. |
| [#512](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/512) | Lockfile-aware RustSec reverse-dependency diagnostics. | Merged; diagnostic only. It does not remediate advisories or update dependencies. |
| [#513](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/513) | Reordered history listing so the read-only settings probe precedes the receipt reservation and mutating database open. Expanded source-order guards and CI path filters. | Merged at `e32ba2c8d9bf5fb1fee8926007bff92fd6fffcf5`; exact-head required checks passed. Main Windows native test was still running at this refresh. |

### 11.3 Current open PR reconciliation

**Public AI — 12 open PRs**

| PR | Purpose | Current treatment |
|---|---|---|
| [#515](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/515) | Reject fractional/unsafe hardware memory and timestamp values in model recommendations; add regression tests. | New small hardening batch. Exact-head CI in progress; do not merge yet. |
| [#516](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/516) | Fresh-main authoritative register reconciliation. | Documentation-only; GitHub reported mergeable/clean, but no check runs were returned for this exact head at refresh. Confirm any required checks before merge. This PR supersedes the stale-base #514. |
| [#501](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/501) | Older engineering batch plan. | Documentation-only; compare with this canonical register before reuse. |
| [#498](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/498) | SBOM workflow. | Stacked on a non-main base; reconcile with current SBOM workflow and exact branch dependency before merge. |
| [#497](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/497) | History receipt metadata privacy tests. | Stacked on dependency/security branch; reconcile with merged #513 and current history implementation. Do not merge directly to main blindly. |
| [#493](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/493) | Privacy-minimised notification metadata contract. | Stacked on older main; inspect current diff and exact tests before reuse. Contract only; not notification transport. |
| [#491](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/491) | High-risk native IPC policy-classification tests. | Stacked on older main; static classification tests do not complete #120 runtime authorization. |
| [#488](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/488) | Native IPC runtime authorization audit gates. | Stacked on older main; documentation only. |
| [#487](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/487) | Disabled-history read-only preflight. | Draft and stacked on older dependency branch; compare with merged #513 before reuse. |
| [#486](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/486) | Cloud-budget approval ordering guard. | Stacked on older main; static guard only. Refresh diff and connect to #120 only if unique coverage remains. |
| [#485](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/485) | React type-package update. | Dependabot PR targeting an older base; refresh lockfile and CI against current main. |
| [#484](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/484) | Local AI preflight receipt outcomes. | Draft and based on older main; compare exact diff with current receipt implementation before reuse. |

**Enterprise AI — 3 open PRs**

| PR | Purpose | Current treatment |
|---|---|---|
| [#420](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/420) | Symmetric snapshot-envelope header validation on seal/open/key-ID parsing, with regression tests. | First CI attempt failed on Rust formatting only across Linux/macOS/Windows. Corrective rustfmt-only commit `27bd057d32b25f3647ed41c3e964a25eb69782f5` pushed; rerun/current exact-head checks must pass before merge. No production anchor is implemented by this change. |
| [#399](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/399) | AES-GCM 0.10.3→0.11.1 dependency update. | Draft, based on stale branch; refresh base, API compatibility and full platform tests before accepting. Do not hand-edit Cargo.lock. |
| [#396](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/396) | Older engineering batch plan. | Documentation-only, stale base; canonical sequencing is now in this register. Reconcile/close after confirming no unique content. |

**Closed as superseded:** [Public PR #514](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/514) was closed without merge after fresh-main PR #516 was opened. Its register updates are represented in #516; no application code or branch was deleted.

### 11.4 Current acceptance backlog — source of truth

| Priority | Public AI | Enterprise AI | Completion evidence required |
|---|---|---|---|
| P0 — security boundary | **#120:** native IPC command-by-command runtime authorization; explicit deny-before-side-effect behavior; receipt coverage. Static manifests/order checks are not sufficient. | **#353 / #90:** customer-hosted HTTP/OIDC service; server-verified principal; tenant derived only from verified identity; service-owned bounded DB transaction; adversarial pool/revocation/forged-tenant tests. | Exact handler/service tests, negative authorization tests, cross-platform CI, customer-hosted IdP + PostgreSQL integration. |
| P0 — rollback and trust | Preserve Public receipt ordering, privacy and fail-closed behavior. | **#356 / #20:** separately administered monotonic anchor provider and verifiable receipts; trusted device/key lifecycle; authenticated leases, replay protection and protected key custody. | External trust-domain transaction, tamper/rollback/recovery/rotation/outage tests, independent review. ADRs and in-database hash chains alone do not satisfy this. |
| P1 — runtime reliability | **#70:** PDF worker resource limits, cancellation, navigation, recovery, freeze/hang handling and installed-package validation. | **#20:** device/lease lifecycle and recovery; service-backed operator-console read path after #353. | Bounded resource tests, cancellation and restart tests, native installed-package checks; customer-hosted service integration. |
| P1 — dependency health | **#173** coordinated AES-GCM/rand/sysinfo migration and individual RustSec advisory remediation. #512 is diagnostics only. | **#414** current lockfile warning remediation; #399 must be rebased and tested as a coordinated API migration. | Fresh lockfile audit, dependency-path evidence, locked tests, Clippy, CodeQL and Windows/macOS/Linux CI. |
| P1 — product onboarding | Complete the agreed first-use flow: discover device/runtime, show a conservative model suggestion, explain task/resource/platform/licence fit where verified, and require explicit user model choice. Existing Quick Start and Model Catalogue are partial foundations, not proof the entire first-run workflow is complete. | Enterprise administrator-approved model/runtime inventory and policies, with evidence provenance and no prompt/private-content sharing. | Real local runtime inventory, clear observed-vs-estimated values, install/selection/inference workflow validation and admin policy tests. |
| P2 — release readiness | Installer signing, recovery, privacy/help, platform packaging and documented limitations. | Customer-hosted deployment, OIDC, production key custody, backups/recovery, monitoring and operational runbooks. | Release checklist, signing/reproducibility evidence and independent review. No release publication without explicit authorization. |

### 11.5 Product decision recorded — Public first-use experience

**Agreed 4 December 2026:** Public AI should present a simple personal, local-first AI assistant as the default first-use experience:
1. Check the device and local runtime only when the user asks.
2. Discover installed local models and display evidence-backed compatibility/resource estimates.
3. Recommend a conservative model when evidence is fresh enough, but let the user explicitly choose; never silently download, install, select or run a model.
4. Keep advanced execution/policy modes separate from the everyday first-use path.
5. Explain clearly when a task is local-capable and when internet/provider assistance is needed. Any external assistance remains task-specific and consent-gated; declining it must not cause a hidden cloud fallback.

**Existing implementation:** Quick Start in `App.tsx`, model catalogue, model-selection preference and hardware recommendation helpers exist. The complete end-to-end first-use flow and real model pull/selection/inference validation remain incomplete. Do not mark the product decision as fully implemented until those gates pass.

### 11.6 New PR validation finding — Enterprise #420

The first #420 workflow attempt failed because `cargo fmt --check` found formatting differences in `integrity_key_provider.rs`; the same formatting-only failure appeared on Linux, Windows and macOS. This was not a cryptographic test failure. A formatting correction was pushed as `27bd057d32b25f3647ed41c3e964a25eb69782f5`. Re-check all jobs on that exact new head. Do not report the PR as green until the rerun is complete.

### 11.7 Governance gates — unchanged

- No human testing until a fresh, evidence-backed self-audit independently scores **both** applications at least 7.0/10.
- No remote worker execution, lease dispatch or Collective Defence until authenticated service identity, tenant isolation, consent, replay protection, protected key custody, independent anti-rollback and recovery gates pass.
- No release publication or signing operation without explicit authorization and appropriate credentials.
- A passing GitHub workflow is not a substitute for physical-device, installed-package, customer-hosted IdP, production key-custody or fleet validation.
- No branches deleted as a cleanup shortcut.

### 11.8 Change log additions — 4 December 2026

| Date | Change |
|---|---|
| 2026-12-04 | Refreshed both repository main SHAs and open PR inventories. Current snapshot: Public 12 open PRs; Enterprise 3 open PRs. This section supersedes older open-PR counts. |
| 2026-12-04 | Recorded Public #513 merge and its history-list receipt-before-mutation ordering safeguard. |
| 2026-12-04 | Recorded Public #515 model-recommendation input hardening; exact-head CI is in progress. |
| 2026-12-04 | Recorded Enterprise #420 snapshot-header validation; first CI attempt exposed a rustfmt-only failure across all three platforms; formatting correction pushed, rerun required. |
| 2026-12-04 | Recorded the agreed Public first-use product direction and distinguished existing Quick Start/model catalogue foundations from the incomplete end-to-end workflow. |
| 2026-12-04 | Replaced stale backlog ordering with explicit P0/P1 acceptance evidence for Public #120/#70/#173 and Enterprise #353/#356/#20/#90/#414. |


## 12. Authoritative refresh — 4 December 2026, after latest merges

This section supersedes all earlier PR counts and CI snapshots above. It is based on a fresh GitHub read after the latest changes. Historical entries remain for traceability and are not current state.

### 12.1 Current repository heads and open PRs

| Repository | Main SHA | Open PRs | Current CI state |
|---|---|---:|---|
| Public AI | `0e7375c82860d890f873c41a9b2b866f305bfc0b` | 10 | Post-merge CI has Rust lint, RustSec, native tests and CodeQL still running; Rust core tests, TypeScript build, frontend audit, workflow lint and IPC manifest parity passed at refresh. |
| Enterprise AI | `0d9f56d82108f092e8cb9f0b3d1855bb7193ab36` | 3 | Post-merge main CI completed successfully, including policy tests, PostgreSQL 16/17 isolation, RustSec, dependency audit, CodeQL, control-plane adapter and SBOM. |

### 12.2 Newly merged Public changes

| PR | Merge commit | Scope |
|---|---|---|
| [#517](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/517) | `d723d8de233aa236290c8a06bfc9e3121be50086` | CI manifest guard requires commands classified as external data transfer to document native consent and approval-before-dispatch. Static guard only; does not implement runtime authorization. |
| [#519](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/519) | `4b302e36989d9610c04f370228d3713438b19681` | Disabled history saves perform read-only settings preflight before receipt reservation/writable SQLite open; repeated disable on a fresh install is a no-op. Adds regression tests and source-order guards. |
| [#520](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/520) | `0e7375c82860d890f873c41a9b2b866f305bfc0b` | Negative test proves malformed/invalid/overlong cancellation IDs are denied before active, pending and finished registries mutate; CI requires the regression. Test-only. |

All three PR exact-head workflows completed successfully before merge. Public main CI is independently running on the resulting main SHA; do not confuse PR-head success with post-merge main completion.

### 12.3 New Enterprise work

[Enterprise PR #421](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/421), head `937bc8f12887dece2a56b7f6c6a4b614df126d07`, adds a negative regression asserting the default control-plane router does not register the device telemetry ingress route and cannot dispatch that request to the read-only overview service. This is a test-only default-deny regression for #353/#90. It does not implement OIDC, verified tenant identity, a live listener, transaction composition or a deployed customer-hosted service. Exact-head CI was still running at refresh.

### 12.4 Current open PR reconciliation

**Public AI — 10 open PRs**

- #501: old engineering batch-plan documentation; reconcile against this register.
- #498: SBOM workflow stacked on a non-main base; compare with current workflow evidence before reuse.
- #497: history receipt privacy tests stacked on an older base; compare with #513/#519 merged behavior.
- #493: privacy-minimised notification metadata contract; contract only, not notification transport.
- #491: high-risk native IPC policy classification tests; static classification, not runtime authorization.
- #488: runtime authorization audit-gate documentation only.
- #487: stale/draft history changes; unique save/disable protections are now in #519, which is merged. Inspect remaining diff before closing; preserve branch.
- #486: cloud-budget approval ordering guard; stacked branch, revalidate exact runtime implementation and base before reuse.
- #485: React type-package update; refresh lockfile/base and full build before merge.
- #484: local AI preflight receipt outcomes; draft and stale-base, compare with current receipt implementation before reuse.

**Enterprise AI — 3 open PRs**

- #421: default telemetry route absence regression; exact-head CI pending.
- #399: draft AES-GCM 0.10.3→0.11.1 migration on stale base; coordinate with #414, do not hand-edit Cargo.lock.
- #396: old engineering batch-plan documentation on stale base; reconcile against this register and close only after checking unique content.

No branch was deleted. PR #518 was closed without merge because its documentation update was superseded by this fresh-main reconciliation; its branch is retained.

### 12.5 Why development is taking longer — evidence-based diagnosis

1. **Cross-layer security acceptance:** a safe user-visible feature often spans React UI, Tauri IPC, Rust handlers, policy/capability checks, consent, receipts, filesystem/network boundaries, persistent state and platform packaging. A UI feature is not complete when only one layer exists.
2. **Stacked/stale PR inventory:** Public has 10 open PRs, several based on older commits. Their changes must be diffed against current main to avoid duplicate or conflicting work; stale PR checks do not establish current-main compatibility.
3. **Incomplete end-to-end services:** Enterprise has policy and router libraries, database migrations and adapter tests, but still lacks the complete customer-hosted OIDC identity host, verified-principal-to-tenant transaction composition, production key custody and independent rollback anchor.
4. **Platform evidence gap:** hosted CI covers Windows/macOS/Linux builds and tests, but cannot prove actual installed-package behavior, OS credential manager semantics, filesystem/network sandbox behavior, device sleep/wake behavior or UI freeze recovery on real machines.
5. **Conservative dependency changes:** Rust crypto, keyring and system-information migrations affect transitive dependencies and platform-specific backends. They need coordinated lockfile/API/feature/MSRV validation rather than quick forced upgrades.
6. **Release gates intentionally add work:** human testing is held until both apps independently reach 7/10 self-audit; signing/release publication is not authorized; Enterprise remote execution and Collective Defence remain disabled until trust, consent, replay, rollback and recovery requirements pass.
7. **Scope is broad and evolving:** Public targets everyday local-first workflows; Enterprise targets a multi-tenant customer-hosted fleet control plane. Trying to complete all domains at once creates dependencies and integration overhead. Small vertical slices with explicit acceptance evidence are safer.

### 12.6 Sequencing rules to reduce elapsed time without lowering assurance

- Work from current main and create small fresh-main branches; do not build new work on stale PR branches unless the dependency is explicit and documented.
- Batch changes by a single acceptance outcome; parallelize only independent Public and Enterprise work.
- For each PR: state exact issue, scope, non-goals, tests and evidence; run format/lint/unit/negative tests, cross-platform CI, dependency/security scans and exact-head review before merge.
- Merge only if exact head is unchanged, all required checks pass, no blocking review remains and mergeability is clean; then verify post-merge main CI.
- Close stale PRs only after unique diffs are reconciled; never delete branches as a substitute for reconciliation.
- Prefer real platform validation when available. Where unavailable, preserve explicit UNKNOWN/NOT RUN states and avoid claiming release readiness.
- Keep the self-audit separate from test scores. Human testing remains prohibited until both independent self-audits reach at least 7.0/10.



## 12. Latest cross-repository reconciliation — 4 December 2026

This section supersedes the older open-PR counts and branch-status snapshots above. Those earlier tables are retained as dated history; use this section for the latest state recorded in this reconciliation. Exact-head checks must still be refreshed before any merge.

### Current repository heads

| Repository | Current `main` SHA | Latest CI evidence |
|---|---|---|
| Public AI | `4eab58edfd9c2b1b18d80b90013ad005a0db98de` | Latest main includes the documentation-only register refresh (#533); code audit baseline remains the pre-register code head. |
| Enterprise AI | `a20452fedb620d52a718044d816041fd92536d5e` | PR #423 exact-head Enterprise CI, SBOM, RustSec, CodeQL and security-watch checks passed before merge. RustSec still reports allowed warnings. |

### Current open PR inventory

GitHub's latest open-PR query returned **9 Public AI PRs and 1 Enterprise AI PR**.

#### Public AI

Recently closed/merged in this reconciliation:
- [PR #533](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/533) merged as `4eab58edfd9c2b1b18d80b90013ad005a0db98de`; documentation-only canonical register refresh.
- [PR #525](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/525) closed unmerged; its intended cloud-budget ordered-marker guard is already present in current `main` via commit `bd19818c97912cf48b2b7132ec0960a8dac6acc8`. Do not replay it.
- [PR #501](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/501) closed as superseded by the canonical register; branch preserved.

| PR | What it represents | Current treatment |
|---|---|---|
| [#530](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/530) | Cargo-generated update of desktop `pin-project-lite` from yanked 0.2.18 to 0.2.19. | Lockfile-only; isolated workflow generated the update and `cargo metadata --locked` passed. Full Windows/macOS/Linux CI, RustSec, CodeQL and filesystem handle-race checks pending. Does not fix other advisories. |

| [#538](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/538) | Recreates the missing static high-risk IPC policy-classification test from stale #491, with stronger parser coverage and additional mutation commands. | Test-only; current-main PR; CI pending. Does not complete runtime authorization #120. |
| [#527](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/527) | Adds a history receipt metadata privacy test proving prompt/output content is not serialized into receipt metadata. | Test and map/checker evidence only; exact-head CI still pending. Replaces the useful part of stale #497 after merge. |
| [#526](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/526) | Records metadata-only local inference preflight outcomes before local capability/model/resource discovery and checks cancellation after queue admission. | Runtime code plus receipt privacy/timeout and static-order tests. Exact-head Windows/macOS/Linux, RustSec, CodeQL, Android and installer checks pending. Review receipt failure paths before merge. |

| [#501](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/501) | Older Public engineering batch-plan document. | Historical documentation; canonical cross-project register is now the source of truth. Do not merge without a unique content review. |
| [#497](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/497) | Older history receipt privacy test branch stacked on a dependency/security branch. | Superseded by fresh-main #527 for the test-only privacy slice; close after #527 merges, preserving the branch. |
| [#493](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/493) | Privacy-minimised Security Watch notification metadata contract. | Contract/DTO and serialization tests only; no notification transport, provider, queue, retry, destination verification or delivery UI. Reconcile its old-base diff before merge. |
| [#491](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/491) | Static native IPC policy-classification regression tests. | Useful guard only; does not complete handler-by-handler denial-before-side-effect audit #120. |
| [#488](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/488) | Native IPC runtime authorization audit gate documentation. | Documentation only; full runtime audit remains open. |
| [#484](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/484) | Older local AI preflight receipt implementation. | Draft/old-base branch; compare against fresh-main #526 and close as superseded only after #526 is merged. Preserve branch. |

#### Enterprise AI

Recently merged: [PR #423](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/423) merged on 4 December 2026 as `a20452fedb620d52a718044d816041fd92536d5e`. It refreshed the historical batch plan's pointer to this register and clarified the exact scope of merged #391/#383; documentation only.

| PR | What it represents | Current treatment |
|---|---|---|
| [#424](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/424) | Cargo-generated update of `pin-project-lite` from yanked 0.2.18 to 0.2.19 in both Enterprise lockfiles. | Lockfile-only; other package blocks verified unchanged. Exact-head locked tests, RustSec, CodeQL and platform CI pending; zbus advisories remain. |

### Current issue and feature gates

| Area | Current evidence | Remaining requirement |
|---|---|---|
| Public IPC authorization (#120) | 45-command source map and targeted fixes/tests; #510 and #513 correct identified history side-effect ordering/classification. | Complete each command's caller authority, scope, consent, preflight, first side effect, cancellation, receipt and denial-test matrix. Static checks are not full authorization proof. |
| Public PDF reliability (#70) | Linux sidecar source has bounded input/output, resource limits, syscall/path restrictions, timeout and truncation rejection. Android and non-Linux desktop paths explicitly return unsupported. | Installed-package navigation/freeze/recovery matrix and Linux device enforcement remain NOT RUN. Do not claim Windows/macOS PDF extraction. |
| Public dependency remediation (#73) | #530 addresses the yanked `pin-project-lite` lock entry only. | Full PR matrix; remaining zbus-family advisories and other dependency warnings require separate compatible updates. |
| Enterprise tenant identity (#353) and service (#90) | Authenticated-principal/route-authorization foundations and PostgreSQL tenant tests exist; no deployed authenticated OIDC/HTTPS host. | Production identity provider, tenant-bound service transaction, durable audit sink, live tenant repositories and independent security review. |
| Enterprise trusted devices/leases (#20) | Device-trust registry and reservation-ledger primitives exist; telemetry ingress remains default-deny. | Complete enrollment/rotation/revocation, authenticated lease acquire/renew/release, replay/clock-skew protection and receiver-side authorization tests. |
| Enterprise independent consent anchor (#356) | ADR and snapshot-anchor foundations exist. | Separately administered monotonic anchor provider, conditional append, recovery/rotation and adversarial rollback/replay testing. |
| Enterprise dependency remediation (#414) | Both Enterprise lockfiles contain yanked `pin-project-lite 0.2.18`; current RustSec also reports three unmaintained zbus-family crates. | Cargo-generated 0.2.19 lock refresh, then separate keyring-core/platform-store migration analysis; a blind keyring major-version bump does not remove all zbus warnings. |

### Cross-chat operating rule

Before any new implementation, compare its files and behavior against current `main`, all open PR heads and the feature/issue rows above. Keep one canonical implementation per feature, separate test/documentation PRs from runtime feature PRs, and record the exact commit and check evidence here after each merge. A merged PR is not a completed product feature unless the feature's integration and platform acceptance criteria are also satisfied.

Remote worker execution, Collective Defence actions, autonomous security changes and unverified PDF extraction remain disabled until their documented gates pass.


## 14. Live PR refresh — 4 December 2026, after further parallel batches

This section supersedes the open-PR counts in Sections 12 and 13. It reflects the latest open-PR inventory at this refresh. Historical counts and older branch notes are retained only for traceability.

### 14.1 Current main heads

| Repository | Current main SHA | Latest post-merge state |
|---|---|---|
| Public AI | `1aeff9f82ffe7466fd9a09b305739ab37447f09a` | PR #498 SBOM workflow merged. Post-merge CI, CodeQL and SBOM workflows were queued at the last read; main completion remains pending. |
| Enterprise AI | `a20452fedb620d52a718044d816041fd92536d5e` | Enterprise #423 documentation update merged. PR-head CI, PostgreSQL 16/17 tenant tests, Windows/macOS/Linux policy tests, CodeQL, RustSec and SBOM passed; post-merge main workflows were queued at the last read. |

### 14.2 Additional current Public PRs

| PR | What it represents | Status / limits |
|---|---|---|
| [#535](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/535) | Fresh-main privacy-minimised Security Watch notification metadata module and versioned local preference contracts. | Typed contract/tests only. No email address, provider, credentials, destination verification, delivery queue, retry, background worker or UI. #183 remains open. |
| [#538](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/538) | Fresh-main high-risk native IPC policy classification regression. Covers cloud/model transfer, selected-folder reads, security-provider queries, persistent mutations, PDF/folder/local-AI/cancellation and peer-preview classes; checks every string-literal match arm and rejects duplicates/unrecognized classes. | Static classification only, automatically discovered by existing Python unittest CI. It is stronger than duplicate PRs #529/#536; those duplicates were closed without merge. Does not prove handler runtime authorization. Current exact head after ReadOnly coverage addition: `49109651d5a11e56268f75a8f3f48372d6f8ee0a`; exact-head CI pending. |
| [#537](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/537) | Fresh-main native IPC authorization checklist, updated to distinguish global invoke filtering, policy/manifest parity, source-order guards and handler-level runtime authorization. | Documentation only; #120 remains open. Exact head `176e165a05ae9f8af2618310ffa2a8337283db04`; exact-head CI pending. |
| [#534](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/534) | Windows/macOS native regression test that PDF extraction remains unavailable while filesystem-and-network sandbox enforcement is unverified. | Fail-closed regression only; does not implement a sandbox, fix the external freeze or satisfy installed-package tests. Exact head `f533b8563f63b1a69f8a8a416e44c5b9c33abdb3`; exact-head CI pending. |
| [#528](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/528) | Ordered source guard for cloud-budget increase approval, decline/cancel/timeout handling, receipt reservation and transactional update. | Static guard only; runtime confirmation and DB compare/recheck already exist. Exact head `915aaa57abba25ba4a4cf8f9bb2b8e86800ada16`; exact-head CI pending. |
| [#526](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/526) | Local inference metadata-only preflight outcome receipts and cancellation recheck after resource queue admission. | Runtime change + tests/guards; exact head `12bd4ed7da2acf1cc978d39ae7c021be1964a864`; CI jobs queued/in progress at last read. Does not finish #120. |
| [#527](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/527) | History receipt privacy regression proving prompt/output strings are not serialized into history receipt metadata. | Test-only; exact head `37a7a4926926bbf8bfc54b04555550a613f81839`; CI jobs queued/in progress at last read. |
| [#530](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/530) | Cargo-generated desktop lockfile refresh of yanked `pin-project-lite 0.2.18` to `0.2.19`. | Only the desktop Cargo.lock is changed; Cargo metadata was verified with `--locked`. The diff includes a Cargo-generated dependency-list ordering change. This fixes the yanked entry only, not the remaining RustSec warnings. Exact-head CI pending. |
| [#533](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/533) | Canonical register refresh, including correction of 17 literal newline sequences that had broken Markdown table rendering. | Documentation only. This is the selected register PR; its latest addendum will record the current live PR inventory. |

### 14.3 Enterprise dependency PR

[Enterprise #424](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/424) updates both Enterprise lockfiles from yanked `pin-project-lite 0.2.18` to `0.2.19`, generated by Cargo. Its declared evidence says `cargo metadata --locked` succeeded for both workspaces and every other package block is unchanged. Exact-head Enterprise policy/HTTP adapter CI, PostgreSQL 16/17, RustSec, CodeQL and SBOM were queued at the last read. This does not resolve the three unmaintained zbus-family warnings; issue #414 remains open.

### 14.4 Open PR counts and stale-branch handling

At this refresh, the current user's open-PR inventory returned **15 Public AI PRs** and **1 Enterprise AI PR**. Public includes #73 diagnostics, #484, #488, #491, #497, #526–#528, #530, #533–#535, #537–#538 and the remaining existing notification/IPC work. Enterprise's only returned open PR is #424.

The following stale PRs are waiting for their fresh-main replacements to pass before closure: #484 → #526; #497 → #527; #491 → #538; #488 → #537. Do not merge their old stacked branches. Duplicate PRs #529, #532 and #536 were closed without merge; their branches remain preserved. Public #531 is a duplicate audit-register refresh and is to be closed in favour of this PR #533 after the register update is reconciled. No branches are deleted.

### 14.5 Current work gates

- Public #120 remains incomplete: the command-classification test, inventory parity, source-order guards and targeted fixes are not a substitute for handler-level authorization and denial-before-side-effect tests.
- Public #70 remains open: #534 only protects the Windows/macOS fail-closed gate. Installed-package B-01–B-10 and D-01–D-07 remain NOT RUN; Linux device enforcement and the external freeze reproduction remain unverified.
- Public #73 remains open: #530 addresses one yanked lock entry; the RustSec reverse-dependency diagnostics PR is separate and does not remediate advisories.
- Enterprise #414 remains open: #424 addresses the yanked `pin-project-lite` version only. The `zbus_names`, `zvariant` and `zvariant_derive` maintenance warnings still require a coordinated keyring/Secret Service migration with platform validation.
- Enterprise #353/#90 remain open: #423 is documentation only. No production OIDC/HTTPS host, verified tenant transaction binding or durable audit service has been deployed.
- Enterprise #356/#20 remain open: no independent monotonic consent anchor or production trusted-device/lease lifecycle exists.

**Evidence rule:** update this register only from exact PR heads and current main commits. Mark queued/in-progress workflows as pending, hosted CI as CI evidence only, and device/installed/customer-hosted tests as NOT RUN until their actual evidence is attached.

## 15. Live cross-project reconciliation — 4 December 2026

This addendum supersedes the earlier PR-count and active-batch snapshots above where they conflict. It records repository evidence observed on 4 December; it does not certify a release.

### 15.1 Exact repository heads and CI state

| Repository | Default branch head observed | Workflow evidence at review | Interpretation |
|---|---|---|---|
| Public AI | `cd814b10079e49b89935adf21d0827e69d6da0e6` — audit-register PR inventory correction | Push-triggered SBOM, UJANI CI and CodeQL runs were queued when checked. | Pending; do not infer pass from a queued run. |
| Enterprise AI | `1102e2bd8ccfbce58f937ea80d16377decf90718` — merged yanked lockfile refresh (#424) | The exact PR head passed Enterprise CI, PostgreSQL 16/17, Windows/macOS/Linux policy tests, RustSec, CodeQL, SBOM, security-watch and the control-plane adapter. New push-triggered main CI, SBOM, CodeQL, RustSec and adapter workflows were queued after merge. | The targeted lockfile correction is merged; post-merge main workflows remain pending and this is not a release gate pass. |

### 15.2 Public AI — updated priority order

| Priority | Work item | Current evidence | Next action / gate |
|---|---|---|---|
| P0 | **#120 — native IPC authorization, consent and receipts** | Still open. Global origin filtering, command classification, manifest parity and source-order checks are useful first-layer controls, not runtime authorization. PR #543 (head `bc3e8f12986e962c5aeaef2be1818c995a39202a`) consolidates compatible preflight/cancellation, history receipt privacy and destructive-history confirmation-order work from #526/#527/#540. Its current exact head is `bc3e8f12986e962c5aeaef2be1818c995a39202a`; seven applicable workflow runs were queued and the unsigned preview-installer job was skipped at the latest review. Earlier attempts on the previous head were cancelled after the branch was updated. The branch compared 12 commits ahead and 1 behind current main; its changed files do not overlap the latest audit-register-only main commit, and GitHub reported it mergeable at review. | Let #543's exact-head CI finish; inspect every failed/pending job; after a verified merge, continue with handler-level authorization and negative tests for selected-folder/filesystem scope, document/PDF, model pull, cloud transfer, history/cache/reminders and alternate entry points. Keep #120 open until every sensitive command has a reviewed matrix row and denial-before-side-effect evidence. |
| P0 | **#70 — PDF, navigation and UI freeze/recovery** | Open. PDF input/output bounds and Linux worker controls exist, but installed-package B-01–B-10 and D-01–D-07 are still NOT RUN; Linux device enforcement is Unknown; Windows/macOS worker isolation remains unavailable or unverified. PR #539 removes unreachable platform-specific sandbox branches from Linux-only code; it does not enable PDF extraction on those platforms. | Preserve fail-closed platform gates. Obtain a reproducible freeze trace/build/OS/action sequence when available; otherwise do not guess a root cause. Keep unsupported PDF paths disabled and do not mark device tests passed. |
| P1 | Dependency remediation (including former #73 diagnostics work) | Issue #73 is closed; its diagnostic objective must not be confused with a clean dependency set. Public #530 is a targeted yanked `pin-project-lite` lock refresh; it is not a complete RustSec remediation. | Keep advisories visible, trace reverse-dependency paths, and use coordinated upstream-compatible migrations with Windows/macOS/Linux CI. No blanket suppressions. |
| P1 | Model selection and real local inference | Ollama remains the confirmed production local adapter; mock inference is test-only. Model recommendation/catalogue work is partial. | Improve truthful runtime/model discovery, hardware fit and task suitability only after current IPC and reliability gates; never silently install, start or switch runtimes or upload prompts. |
| Release hold | Human testing and release readiness | The agreed threshold remains at least 7/10 for each app, but no score alone substitutes for evidence. | No human testing or release-ready claim until exact-head CI, integration, installed-package/device, privacy and platform gates are documented. |

Public PR coordination:
- PR #548 (fresh-main head `ac33801b51c8f7706d4974b00c1ef2b236ccf163`) is the consolidated candidate for the compatible changes from #526/#527/#540. It is based on current main and carries seven files. Old #543 is closed unmerged as superseded; its branch is preserved. Exact-head CI is queued; do not merge until all required checks pass.
- PR #551 is the fresh-main documentation checklist; PR #550 is the fresh-main policy-classification regression test. Old #537/#538 are closed unmerged as superseded. Neither replacement proves handler-level authorization.
- PR #549 is the fresh-main PDF worker platform-boundary regression; old #545 is closed unmerged as superseded. It does not resolve #70.
- Do not replay the closed #525/#528 changes: the cloud-budget ordered guard is already on main, and #528 would have weakened it.

### 15.3 Enterprise AI — updated priority order

| Priority | Work item | Current evidence | Next action / gate |
|---|---|---|---|
| P0 | **#353 — authenticated tenant identity and transaction boundary** | Open. Merged #391/#410 supply authenticated-principal and route/resource authorization primitives; #421 adds a default-deny telemetry-ingress regression. There is still no production OIDC/HTTPS deployment, verified identity-to-tenant transaction binder, durable production repository/audit sink or real customer-hosted IdP deployment test. | Follow the proposed ADR/review gate. Do not enable tenant-mutating routes, lease dispatch or remote execution until the production identity adapter, service-owned bounded DB transaction, revocation, forged-tenant, pool-reuse and SECURITY DEFINER tests plus independent review are complete. |
| P0 (dependent) | **#356 — independent consent-chain rollback anchor** | Open; design ADR only. No separately administered monotonic compare-and-append provider, independently verifiable receipt, or snapshot-restore/outage/recovery path exists. | Keep pending until #353 is complete and an external trust-domain provider with atomic conditional append and recovery tests is available. A KMS/HSM or another local database table is not a monotonic anchor. |
| P1 | Dependency hygiene | PR #424 merged at `1102e2bd8ccfbce58f937ea80d16377decf90718`, updating both Enterprise lockfiles from yanked `pin-project-lite 0.2.18` to `0.2.19` after exact-head CI, PostgreSQL 16/17, Windows/macOS/Linux policy tests, RustSec, CodeQL, SBOM, security-watch and control-plane adapter checks passed. Its post-merge main workflows were queued at review. It does not resolve the unmaintained zbus-family advisories. PR #399's AES-GCM 0.11.1 bump has green checks on its old head, but that branch is stale, behind current main and currently not mergeable; its API/lockfile migration must be reconciled on a fresh current-main branch before consideration. | Do not merge stale #399. Rebase/transplant only after checking the current keyring provider implementation and regenerate lockfiles with Cargo; require full locked tests, RustSec, CodeQL and platform CI. Do not hand-edit lockfiles. |
| P1 | **#90 — self-hosted authenticated control plane** | Open. The control-plane crate is a router library, not a deployed listener; current telemetry-ingress path is default-deny. | Keep first live milestone read-only and service-backed; require a test IdP, PostgreSQL, durable tenant repositories/audit, HTTPS deployment boundary and adversarial API/browser tests. |
| Release hold | Remote execution, lease/consent mutation and Collective Defence | Not production-ready; trust and anchor prerequisites remain incomplete. | Keep disabled until identity, dual consent, transaction/lease/replay, protected key custody, independent rollback anchor, OS isolation, resource enforcement, recovery and independent review pass. |

Enterprise PR coordination:
- PR #424 is merged at `1102e2bd8ccfbce58f937ea80d16377decf90718`; verify the post-merge main workflows independently. The unmaintained zbus-family advisories remain unresolved.
- PR #399 is stale and non-mergeable. Its prior green CI applies only to its old head and does not authorize merging into current main.
- Keep the issue #353 → #356 dependency explicit. Do not create a local-only substitute for the independent rollback authority.

### 15.4 Cross-project execution rules

1. Work in parallel only on non-overlapping batches; one owner/PR per shared source file or policy contract at a time.
2. For every new change, inspect current main, open PRs, issue comments and exact changed-file lists first. Prefer a fresh-main transplant of unique work over stacking stale branches.
3. Record implementation, unit tests, exact-head CI, integration, device/customer-hosted validation and independent review as separate evidence levels.
4. A queued, cancelled, skipped or stale-head workflow is not a pass. A successful static guard is not runtime authorization; hosted CI is not installed-package/device evidence.
5. Do not merge until all required exact-head checks pass, the PR is mergeable, and the reviewed diff has no duplicated or weakened security guard.
6. Continue to keep human testing on hold until both Public and Enterprise independently meet the agreed 7/10 self-audit threshold and all mandatory safety/release gates are evidenced.

### 15.5 Additional Public folder-import efficiency batch

PR [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546), head `646fcf2a4c4ffb281483a288dc81f9e925c79ea8`, changes only `apps/desktop/src-tauri/src/folder_import.rs`. Analysis-only folder imports now use the lightweight selected-folder capability snapshot and avoid probing Ollama. When the user explicitly requests a model, the command uses the bounded full capability snapshot and derives the Ollama decision from that same snapshot, avoiding a duplicate health request and inconsistent observations. A focused unit test covers missing, unavailable and available Ollama capability states. GitHub reported the PR mergeable; exact-head Rust tests, lint, Windows/macOS/Linux native tests, CodeQL, dependency audit and installer checks were queued at review. This is a narrow efficiency improvement, not completion of #120. The change was checked against the current open-PR changed-file inventory; no other open Public PR at review touched `folder_import.rs`.

### 15.6 Public PDF platform-boundary consolidation

PR [#545](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/545), exact head `51db446e145a048821a99806d4cddc6fd3375e48`, is a fresh-main one-file consolidation of the unique changes from #534 and #539. It removes unreachable Windows/macOS sandbox branches from the Linux-only worker implementation, preserves the explicit fail-closed unsupported-platform stubs, and adds a regression test proving extraction remains unavailable without a verified filesystem-and-network sandbox. The branch is 1 commit ahead/0 behind current main and GitHub reported it mergeable. Its applicable CI, CodeQL, SBOM, Android compatibility, security-watch and installer checks were queued at review; unsigned preview installers were skipped. This does not enable Windows/macOS PDF extraction or satisfy installed-package B-01–B-10 and D-01–D-07. Keep #70 open and do not close #534/#539 until #545 passes exact-head checks.


### 15.7 Latest PR and dependency reconciliation — 4 December 2026 (11:59 IST)

Exact repository heads at this reconciliation:
- Public AI `main`: `503f7f0253c6e2cfbf81cff49f994c9a610ad94a`.
- Enterprise AI `main`: `1102e2bd8ccfbce58f937ea80d16377decf90718`.

Dependency results:
- Public PR [#530](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/530) has been merged at `503f7f0253c6e2cfbf81cff49f994c9a610ad94a`. It changes only `apps/desktop/src-tauri/Cargo.lock`, moving `pin-project-lite` from yanked `0.2.18` to Cargo-generated `0.2.19`. All exact-head Public checks passed: CI, CodeQL, SBOM, Android native compatibility, filesystem handle-race tests, security-sensitive change watch and installer-size audit. Unsigned preview installers were skipped by workflow policy. This is a targeted lock refresh, not a full dependency advisory cleanup; issue #73 remains open for broader dependency hygiene.
- Enterprise PR [#424](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/424) is merged. Both Enterprise lockfiles now contain `pin-project-lite 0.2.19`; its exact-head CI, CodeQL, SBOM, RustSec, security-watch and control-plane adapter checks passed. Issue #414 remains open because the three unmaintained zbus-family warnings are not resolved by this bump.
- The earlier temporary lock-refresh branches are not merge candidates. Enterprise's generated lock refresh is already in main through #424. Public's only lock change is now in main through #530. No Cargo.lock was hand-edited.

Current Public open PRs (7 returned by the latest inventory):
- [#535](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/535) — privacy-minimised Security Watch notification metadata DTO/contract only. No email transport, recipient storage, queue, delivery, retries or provider integration; exact-head checks pending.
- [#537](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/537) — documentation checklist distinguishing invoke filtering, policy/manifest parity, static source-order guards and runtime handler authorization. Documentation only; #120 remains open.
- [#538](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/538) — static IPC policy-classification regression test for high-risk commands. It does not prove runtime authorization or denial-before-side-effect; CI was queued and CodeQL in progress at this read.
- [#543](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/543) — consolidated local inference preflight receipts, cancellation-first ordering, history receipt privacy, and destructive-history confirmation/order guards from the overlapping #526/#527/#540 work. After source review, a literal-escape defect in the new Python async-helper boundary parser was corrected in commit `8cca5891f008df18a5aa043d3daa218af89b0727`; exact-head CI has restarted and is pending. The parser fix is a test guard correction, not a runtime behavior change. Keep #120 open.
- [#544](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/544) — this live cross-project audit-register refresh. Its own exact-head CI was queued at the latest read; do not treat the register as updated on main until this PR merges.
- [#545](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/545) — PDF worker remains Linux-only; unsupported platforms return an explicit fail-closed error and receive a regression test. No Windows/macOS PDF sandbox is implemented, and installed-package/device tests remain NOT RUN; #70 stays open.
- [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546) — folder import avoids unnecessary Ollama health probes for analysis-only work and derives model availability from one bounded capability snapshot when a model is explicitly selected. The PR also edits the same source-order checker as #543. Source review found and fixed a literal-newline parser defect in its new helper-boundary guard (latest head `646fcf2a4c4ffb281483a288dc81f9e925c79ea8`). Do not merge either branch until #543's exact-head checks finish; then reconcile the shared checker diff on current main. Exact-head checks for this updated head have not yet appeared.

Enterprise currently has no open PRs in the latest user-PR inventory. Its highest-risk work remains issue #353 (production tenant identity/service boundary), #356 (independent consent rollback anchor), #20 (trusted-device/lease lifecycle), #90 (production self-hosted control plane), and #414 (remaining dependency maintenance warnings). Merged PRs #383/#391/#412/#415/#416/#421/#424 are foundations or targeted improvements, not production completion of those issues.

Do not close the old overlapping branches until the fresh replacement passes and the exact unique diffs are verified. Do not merge #543/#538/#544/#545/#546 while any required exact-head workflow is queued, running, failed, or stale. Human testing remains on hold until both apps independently satisfy the agreed evidence-based 7/10 gate.


### 15.8 Current-main replacements and exact inventory — 4 December 2026

The canonical register itself is now merged through PR [#547](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/547), commit `9065583e5ebf6b9306e47acd2cfdbf0c74fcf901`. The 4 December inventory now contains **6 open Public PRs and 0 open Enterprise PRs**. Exact Public heads and their current meaning:

| PR | Exact head | What it represents | Current status |
|---|---|---|---|
| [#535](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/535) | `adb9e10942ebf6be2a9ad1cdf51c01a4d147f657` | Privacy-minimised Security Watch notification metadata contract. | Open; checks queued/in progress. No delivery provider, recipient management, queue or retry system. It touches `lib.rs`, so rebase after #548 rather than merge against an old base. |
| [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546) | `646fcf2a4c4ffb281483a288dc81f9e925c79ea8` | Avoid redundant Ollama health probes for analysis-only folder import; derive requested-model availability from a single bounded capability snapshot. | Open; parser newline defect fixed. Its branch predates current main and shares `check_native_ipc_sensitive_boundaries.py` with #548. Rebase/transplant after #548 merges; do not merge yet. |
| [#548](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/548) | `ac33801b51c8f7706d4974b00c1ef2b236ccf163` | Fresh-main seven-file local inference preflight receipts, cancellation-first ordering, history receipt privacy and destructive-history confirmation/order regression. | Open; exact-head Rust, Linux/Windows/macOS, Android, CodeQL, SBOM, policy parity and installer checks queued. Static guards do not complete #120. |
| [#549](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/549) | `2be30a88c77398d383fd3abfba57850ac735473e` | Fresh-main one-file PDF platform boundary: Linux-only isolated worker and explicit fail-closed unsupported-platform test. | Open; exact-head checks queued. No Windows/macOS PDF extraction; #70 and installed-package/device tests remain open/NOT RUN. |
| [#550](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/550) | `612f97aa90e15cd87d65b670469a35dee5f7bcd4` | Fresh-main standalone high-risk IPC policy-classification unittest. Existing CI discovers `scripts/test_*.py`; this is classification evidence only. | Open; exact-head CI queued. Does not prove runtime authorization. |
| [#551](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/551) | `2f201633f3ace18dc3905b3b6b866936e5534acf` | Fresh-main documentation checklist for global invoke filtering, inventory parity, source-order guards, runtime authorization and alternate-entry review. | Open; exact-head documentation workflow jobs queued. Documentation only; #120 remains open. |

Superseded old PRs were closed **without merging** and their branches retained: #543 → #548, #545 → #549, #538 → #550, #537 → #551, #544 → #547. No branches were deleted. PR #546 and #535 remain open but must be rebased after #548 because they touch shared checker/lib.rs files respectively.

Merged dependency status remains: Public #530 at main commit `503f7f0253c6e2cfbf81cff49f994c9a610ad94a`; Enterprise #424 at main commit `1102e2bd8ccfbce58f937ea80d16377decf90718`. Both Enterprise lockfiles and the Public desktop lockfile now use `pin-project-lite 0.2.19`. Remaining zbus maintenance warnings are not resolved.


### 15.9 Live integration, governance and Enterprise lease test update — 4 December 2026 (12:20 IST)

Exact repository heads at this update:
- Public AI main: `d15abd66eadf17763d503aa802ee7a571685e90d`.
- Enterprise AI main: `1102e2bd8ccfbce58f937ea80d16377decf90718`.

**Current open PR inventory:** 7 Public PRs and 2 Enterprise PRs. Public: #535, #546, #554, #555, #556, #557 and #558. Enterprise: #425 and #426. The register-update PR itself is not counted in this steady-state inventory.

Public PRs:
- [#554](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/554), head `022adf2c84466c5fa7ba15c834a096cdf1e551d2`: fresh-main seven-file local inference preflight/history privacy/cancellation-order security batch. Exact-head Rust, Windows/macOS/Linux, Android, CodeQL, SBOM, policy-parity and installer checks are queued; no merge until all pass. #120 remains open.
- [#555](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/555), head `16cd3397b6660ea2bd54b347daca24b93f993e20`: fresh-main Linux-only PDF worker and fail-closed unsupported-platform regression. Checks queued; no Windows/macOS sandbox and no installed-device PDF matrix. #70 remains open.
- [#556](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/556), head `37d4e6429b5ce2f78da962a419af940c305f5e32`: fresh-main standalone high-risk IPC policy-classification unittest, automatically discovered by the existing Python unittest discovery command. Checks queued; classification only, not runtime authorization.
- [#558](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/558), head `2bc25648d44ee74df2edb5c0023d21f26c04beb8`: fresh-main documentation checklist for global invoke filtering, policy parity, source-order guards, handler authorization and alternate-entry review. Checks queued; documentation only.
- [#557](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/557), head `63981862385444f96fdfcdbb8ed5f5f76440cffa`: end-to-end integration readiness matrix in `docs/INTEGRATION_CONTRACT_DRAFT.md`. It distinguishes shared v1 task-contract artefact parity from legacy protocol incompatibility and the missing authenticated identity, consent, atomic replay/lease, dispatch, status/receipt, model inventory and deployment lifecycle. Documentation only; no transport or execution enabled. Exact-head CI queued.
- [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546), head `646fcf2a4c4ffb281483a288dc81f9e925c79ea8`: folder-import performance improvement that avoids redundant Ollama health probes. The parser literal-newline defect has been corrected, but its branch is behind current main and it shares the IPC source-order checker with #554. Rebase after #554 merges; do not merge this old head.
- [#535](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/535), head `adb9e10942ebf6be2a9ad1cdf51c01a4d147f657`: privacy-minimised notification metadata/preferences contract only. No email provider, destination ownership verification, queue, retry or delivery. It also touches `lib.rs`; rebase after #554 to avoid overlapping changes.

Enterprise PRs:
- [#425](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/425), head `f9cdc5e5006d0975a07f8352376d80874038bfa0`: test-only negative coverage proving lease renew/release requests signed for the wrong route or with a substituted body are rejected before reservation revision or CPU/RAM accounting changes. Exact-head CI, RustSec, CodeQL, SBOM, security watch and control-plane adapter checks are queued. This improves lease-control evidence but does not complete #20/#90/#353 or enable remote execution.
- [#426](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/426), head `94347c033933111563dd1bd5b55fd18c8a6eead0`: matching Enterprise end-to-end integration readiness matrix in `docs/INTEGRATION_CONTRACT_DRAFT.md`. Documentation only; checks queued. Shared v1 contract artefacts do not make Public peer envelope v2 and Enterprise WorkloadManifest v1 wire-compatible.

**Enterprise #399:** Dependabot AES-GCM 0.11.1 migration remains open, 3 commits ahead / 76 behind main and non-mergeable. Its old green CI is not current-main evidence. Do not merge it; a fresh-main cryptographic migration requires API review and exact-head platform/keyring/RustSec/CodeQL/control-plane tests.

**Branch protection governance:** Public issue [#447](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/447) and Enterprise issue [#351](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/351) both record a finding that main was reported as unprotected (`protected: false`) with required status checks disabled. The current GitHub integration cannot read the branch-protection endpoint (403 permission response), so this update does not claim an independent re-verification. No settings were changed. Repository owner/admin action is required to confirm and enforce PR-only changes, independent approval, exact-head CI/security checks, conversation resolution and no force-push/deletion.

Merged dependency fixes remain: Public #530 and Enterprise #424 both update the relevant Cargo lockfiles to `pin-project-lite 0.2.19`; this does not resolve Enterprise's zbus 5.x unmaintained-package advisories (#414). The keyring 4.2.0 default Secret Service store still resolves zbus 5.19.0 in its published lock, so a blind keyring major-version bump is not a valid remediation. The safe migration depends on a zbus-6-compatible backend or a separately reviewed alternative with platform-specific integration evidence.

The human-testing hold remains unchanged: no human testing or release-ready claim until both apps independently meet the evidence-based 7/10 threshold and all mandatory platform, privacy, authorization, integration and deployment gates are documented. Remote execution, consent mutation and Collective Defence remain disabled.


## 18. 4 December 2026 — IPC handler correction, product independence and customer OIDC decisions

### Repository heads and open implementation slices
- Public main at start of this batch: `36936976fcc5f3f577247d9c52bb7c9f69d7dfd2`.
- Enterprise main at start of this batch: `1102e2bd8ccfbce58f937ea80d16377decf90718`.
- Public [#562](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/562), head `1aef5992dddd9d91f4d73450bf4af70202907984`: moves the document workflow Fortress/Smart-only check before task registration/probes and applies `require_local_operation` before planning, receipt creation and managed execution. Extends source-order regression checks. One handler correction only; #120 remains open.
- Public [#566](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/566), head `69d030a132db32be104f05e06e6cb78bdc6eb16b`: product-independence boundary and optional explicit contract handoff.
- Enterprise [#428](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/428), head `3ce78cc7560e0e9aaf00aec511bd163df62bfbed`: provider-neutral OIDC/customer trust decisions; Keycloak is a disposable CI reference IdP only, not a production mandate.
- Enterprise [#429](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/429), head `e16a419c2aff77e5bfd9ed2837dc90d6861f5e4a`: mirrored product-independence boundary.

All four PRs are draft/open. Their latest workflow snapshots are queued; unsigned Public preview installer jobs were skipped. No checks are claimed passed and no PR was merged in this batch.

### Public #120 — current source finding
The current native command security map contains 45 command entries. The main Tauri module has 24 command handlers; additional handlers live in modules such as history, folder import, search/cache and reminder storage. The global invoke gate validates the main window/origin and explicit command classification, but does not itself enforce each handler's capability, consent, path/data scope or receipt requirements. Existing source-order scripts are regression guards, not runtime authorization proof.

A source review found `execute_document_workflow` checked Fortress/Smart mode inside the managed task closure and did not call `require_local_operation` before receipt/task execution. PR #562 corrects that specific gap. Remaining work: enumerate all registered handlers including module commands, inspect alternate entry points, add behavior-level negative tests proving denial before filesystem/database/network/process effects, verify receipt coverage and obtain independent security review. Do not close #120 until the full matrix is complete.

### Public/Enterprise independence and integration sequence
The two product boundary PRs state that each application must build, install, update and run without the other repository, runtime, service, database, identity provider or agent. Shared schemas are copied/versioned contract artefacts, not shared runtime libraries. Optional handoff must be explicit, version-negotiated, previewed, scoped and auditable. Public peer envelope v2 and Enterprise WorkloadManifest v1 remain distinct; no implicit adapter or remote execution is enabled.

Sequence: schema parity/version negotiation → loss-aware mapping and negative tests → explicit export/import → authenticated Enterprise OIDC/tenant intake → separate owner and admin approval → atomic replay/idempotency + consent + lease → authenticated transport/receiver authorization → monotonic status/cancellation → signed worker/tenant receipt and output digest verification → deployment, isolation, recovery and independent security acceptance.

### Enterprise OIDC and customer gates
Recommended policy: use each customer's existing OIDC provider; do not mandate a vendor. Evaluate Entra ID, Okta, Keycloak, Ping and Google Cloud Identity against the same conformance suite where supported. Use a disposable Keycloak realm for CI only. Require Authorization Code + PKCE, strict issuer/audience/signature/JWKS/nonce/state/expiry checks, server-side tenant and role mapping, MFA/conditional access for privileged roles and separate device authentication. Customer inputs still required: issuer/client/audience, tenant claim, group-role mapping, MFA policy, lifecycle/SCIM, hosting platform, key custody, independent monotonic consent anchor, TLS/mTLS trust, data residency/retention, RPO/RTO, SIEM/audit, workload/OS isolation profile and independent assessor. No production IdP or trust provider is configured.

### Coordinated dependency issue #414 / Public #73
Fresh Enterprise main lock blob `6dcc6ea55036cb320be199f1d860b859386b7fa6` and Public desktop lock blob `4baa2b0a26cd7f836fac9a1d23c039ea6ff86cce` both show keyring 3.6.3 → secret-service 4.0.0 → zbus 4.4.0 → zbus_names 3.0.0 / zvariant 4.2.0 / zvariant_derive 4.2.0. pin-project-lite is 0.2.19 in both; the older yanked 0.2.18 evidence is stale. A blind keyring 4.2.0 bump is not sufficient: its published lock resolves zbus 5.19.0 and still includes standalone zbus_names/zvariant crates. A keyring-core + explicit native-store migration or DBus-backed Linux Secret Service backend is only a candidate spike; validate API compatibility, headless Linux, binary secrets, packaging and Windows/macOS store behavior before choosing. Do not manually edit lockfiles or weaken fail-closed/no-plaintext behavior.

### Status discipline
No issue is closed by this section. Remote execution, Collective Defence mutation, automated endpoint actions and production consent/lease authority remain disabled. Human testing remains on hold until both apps independently meet the agreed evidence-based 7/10 threshold and mandatory platform/security gates pass.


### 18.1 Additional Public #120 module source-order guard — 4 December 2026

Public PR #562 was extended at head `4642f5b867c94daf6533b65f6fbcd58d7e068a1a`. Its source-order checker now covers six more native module commands: duplicate-file scan, large-file scan, recent-file scan, local search, reminder management and search-cache settings. Marker-presence/order was inspected against the current source for all six. Exact-head CI has been restarted and remains queued/pending; no pass is claimed.

This adds regression protection for capability revalidation after the native folder picker and before filesystem traversal, native reminder confirmation before starting storage work, and native cache opt-in confirmation before receipt/database mutation. It remains a static source-order check—not runtime authorization proof. Behavioral denial-before-side-effect tests, remaining command/module review, alternate entry points and independent security review remain required for #120.


## 19. Live inventory, A–E batch and duplication reconciliation — 4 December 2026

This section supersedes the earlier 4 December open-PR snapshots where they conflict. It is an evidence register, not a declaration that every tracked feature is complete. The Public repository remains the **single canonical cross-chat register** for both applications; the Enterprise register is a pointer plus Enterprise technical documents.

### 19.1 Exact repository baselines

- Public AI main: `36936976fcc5f3f577247d9c52bb7c9f69d7dfd2`.
- Enterprise AI main: `1102e2bd8ccfbce58f937ea80d16377decf90718`.
- Current open-PR inventory after superseding and closing Public #560: 10 Public PRs and 7 Enterprise PRs. The inventory below records the distinct work, not just PR titles.
- Branch protection could not be independently read through the GitHub integration. The last recorded finding was `protected: false` with required checks disabled. Public #447 and Enterprise #351 remain owner/admin gates; no settings were changed.

### 19.2 Public AI — current open PR inventory and disposition

| PR | Purpose / changed surface | Current disposition |
|---|---|---|
| [#567](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/567) | Consolidates the unique integration-readiness and IPC-authorization runtime-audit documentation into `docs/INTEGRATION_CONTRACT_DRAFT.md` and `docs/IPC_AUTHORIZATION_RUNTIME_AUDIT.md`. | Fresh-main documentation consolidation; use as the single Public readiness/audit document. Supersedes the earlier #557/#558 content; do not recreate those documents. |
| [#568](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/568) | This canonical register update. | Keep as the sole register PR for this batch; includes earlier integration evidence and this live inventory. |
| [#562](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/562) | Targeted local document workflow authorization correction and expanded source-order guards for selected-folder scans, local search, reminders and cache settings. Files: `lib.rs`, `check_native_ipc_sensitive_boundaries.py`. | Security implementation + static regression guard. Exact-head checks are queued/pending; unsigned preview installers skipped. Does **not** complete #120. |
| [#566](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/566) | Product independence boundary; documentation only. | Keep as the Public side of the matching Enterprise #429 document. No runtime bridge. |
| [#565](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/565) | High-risk native IPC policy-classification regression tests. | Test-only; branch is behind current main and must be refreshed before merge. Not runtime authorization proof. |
| [#563](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/563) | Local preflight/history receipt hardening across `history.rs`, `lib.rs`, security map and three check/test scripts. | Distinct history/preflight work, but overlaps #562 and #546 in `lib.rs` and/or the sensitive-boundary checker. Branch comparison: 13 commits ahead / 5 behind main. Rebase and reconcile sequentially; do not merge alongside the overlapping branches. |
| [#564](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/564) | Linux-only PDF worker and fail-closed unsupported-platform behavior in `task_engine.rs`. | Distinct PDF reliability slice; 1 ahead / 4 behind main. Refresh before merge. #70 and installed-package/device tests remain open/NOT RUN. |
| [#559](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/559) | Shared contract manifest integrity test. | Intentional counterpart to Enterprise #427; exact-head CI queued. Does not prove authenticated runtime integration. |
| [#560](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/560) | Earlier register-only update. | Closed as superseded by the expanded #568 register update. The unique earlier section-17 integration evidence is carried forward and refreshed in section 19; the old branch is preserved for traceability. |
| [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546) | Avoids redundant Ollama health probes during analysis-only folder imports; modifies `folder_import.rs` and the shared sensitive-boundary checker. | Distinct performance improvement, but checker overlaps #562/#563. Branch comparison: 7 ahead / 4 behind main. Rebase after #562 and combine checker changes deliberately; do not merge on the stale base. |
| [#535](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/535) | Privacy-minimised Security Watch notification metadata contract; `lib.rs` and `security_notifications.rs`. | Metadata/preferences foundation only. No provider, queue, transport, delivery UI or email sending. Check its `lib.rs` diff against #562 before merge. |

**Public #120 remains open.** The 45-command security map, policy-classification tests, source-order guards and targeted handler corrections are not complete handler-level authorization. Remaining acceptance evidence: every registered command and alternate invocation path mapped to caller authority, tenant/user scope, consent, path/data scope, capability revalidation, first side effect, cancellation and receipt semantics; behavior-level negative tests must prove denial before filesystem/database/network/process effects. Independent security review is required.

### 19.3 Enterprise AI — current open PR inventory and disposition

| PR | Purpose / changed surface | Current disposition |
|---|---|---|
| [#430](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/430) | Updates cargo-audit tooling and scans both Enterprise lockfiles in CI. | CI/tooling improvement only; does not remediate the zbus/keyring dependency path in #414. |
| [#426](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/426) | Enterprise counterpart of the integration-readiness matrix. | Documentation only; its latest observed workflow runs were cancelled. Re-run exact-head checks before merge. |
| [#429](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/429) | Enterprise product-independence boundary. | Intentional counterpart to Public #566; no cross-product runtime dependency. |
| [#428](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/428) | Provider-neutral OIDC and customer trust decisions. | Documentation/architecture gate only. No production IdP, credentials, tenant mapping or consent-anchor service configured. |
| [#427](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/427) | Shared contract manifest integrity test. | Intentional byte-identical test counterpart to Public #559; exact-head CI queued. |
| [#425](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/425) | Negative tests for lease route/body binding before reservation or resource-accounting mutation. | Test-only. Exact-head CI was queued/in progress; no full enrollment/revocation/production lease lifecycle. |
| [#399](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/399) | Dependabot AES-GCM 0.10.3 → 0.11.1 migration. | Stale/diverged from prior audit (3 ahead / 76 behind). Do not merge; require a fresh-main cryptographic API migration and full platform/keyring review. It is not a duplicate of #430, which changes CI tooling only. |

### 19.4 Intentional parity versus accidental duplication

- Public #559 and Enterprise #427 intentionally carry the same manifest-integrity test because each repository must validate its own vendored contract files independently. This does not create a shared runtime package.
- Public #566 and Enterprise #429 intentionally mirror the product-independence contract in their respective repositories.
- Public #567 and Enterprise #426 intentionally maintain matching readiness matrices in separate repositories. Public #567 consolidates the unique content previously split across the old #557/#558 drafts; avoid opening another copy.
- Public #568 is the canonical register update. Public #560 is an earlier register-only draft and is superseded; preserve the branch but close the PR after this section is committed.
- Public #562, #563 and #546 touch overlapping `lib.rs` and/or `check_native_ipc_sensitive_boundaries.py` surfaces. These are not identical features, but they can overwrite each other's guards or produce merge conflicts. Merge/reconcile one at a time, starting with #562 only after all its exact-head checks pass, then refresh #563 and #546 against the resulting main.
- Public #535 also touches `lib.rs`; check its exact diff against the security changes before merging.
- Public #564 and #565 are separate PDF and policy-test work, but their branches are behind main and require fresh-main validation.
- Enterprise #430 is audit-tool CI; #399 is a crypto dependency migration. They are related to supply-chain health but not interchangeable.

### 19.5 Current open issue inventory — do not let discussed work disappear

**Public AI**

| Issue | Work tracked | Status boundary |
|---|---|---|
| [#120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) | Native IPC capability, consent, side-effect and receipt audit. | P0; incomplete. |
| [#70](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/70) | PDF worker, navigation, freeze and recovery reliability. | P0/P1; installed-package/device evidence not run. |
| [#173](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/173) | Coordinated AES-GCM, rand and sysinfo major migrations. | Open; separate from targeted RustSec advisory remediation. |
| [#412](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/412) | Cross-repository task-contract compatibility and receipt integration. | Open; schema parity is not authenticated runtime integration. |
| [#447](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/447) | Main branch protection and required CI/review gates. | Owner/admin gate; settings not changed. |
| [#542](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/542) | Public RustSec warnings/yanked dependency remediation. | Open. Earlier #73 diagnostic issue is not a substitute for this remediation. |
| [#183](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/183) | Optional verified email notifications. | Not implemented as delivery; metadata contract only. |
| [#419](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/419) | Consent-based OS screenshot capture and chat attachment. | Open; distinct from metadata-only image inspection. |
| [#44](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/44) | Lightweight OS-backed everyday utilities. | Open; reuse OS APIs, avoid heavy dependencies. |
| [#67](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/67) | Minimum Windows/macOS/Linux support matrix. | Open; must be evidence-backed. |
| [#179](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/179) | Local-first Security Watch. | Open; distinguish local detection from external notification delivery. |
| [#45](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/45) | Controlled alpha readiness gates and cross-platform test plan. | Open; human-testing hold remains. |
| [#46](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/46) | Everyday Tools local computer-assistant workspace. | Open; bounded local tasks first. |
| [#83](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/83) | Local-first reminders and daily agenda. | Open; CRUD is not background notification scheduling. |
| [#168](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/168) | Android-only scope/complexity evaluation. | Open; stop gate applies. |

**Enterprise AI**

| Issue | Work tracked | Status boundary |
|---|---|---|
| [#414](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/414) | OS-keyring/zbus RustSec and dependency remediation. | Open; #430 tooling is not remediation; #399 stale. |
| [#90](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/90) | Self-hosted authenticated HTTP control plane. | Open; no production listener/IdP. |
| [#356](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/356) | Independent monotonic consent checkpoint anchor. | Open; customer trust provider required. |
| [#353](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/353) | Bind tenant DB context to authenticated server identity. | Open; OIDC principal and server-derived tenant transaction still required. |
| [#20](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/20) | Trusted device enrollment, key lifecycle and authenticated leases. | Open; #425 is test-only. |
| [#351](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/351) | Main branch protection and review gates. | Owner/admin gate; settings not changed. |
| [#65](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/65) | Customer-selectable Infrastructure Shield profiles. | Open; policy/configuration work, not autonomous endpoint action. |
| [#26](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/26) | Tenant-isolated fleet/operator cache. | Open; only after verified tenant boundary. |
| [#257](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/257) | Evidence-qualified model-to-task matching. | Open; no model placement based on synthetic data. |
| [#352](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/352) | Cross-process OS key lifecycle serialization. | Open; key custody and crash/restart semantics. |
| [#39](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/39) | Organisation and individual opt-in for Collective Defence. | Open; mutation remains disabled. |
| [#35](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/35) | Governed cross-endpoint cyber-defence. | Open; do not enable before trust, consent and independent review. |
| [#23](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/23) | Network-operator and read-only fleet dashboard workflows. | Open; synthetic data must remain labelled. |
| [#21](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/21) | Enterprise Control Plane UI. | Open; after authenticated trust services stabilize. |
| [#53](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/53) | Tenant-governed Intelligence Planner. | Open; no autonomous workload dispatch. |
| [#50](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/50) | Customer-controlled Security Centre orchestration. | Open; external tools remain customer-owned and explicitly approved. |
| [#95](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/95) | Tenant-governed Security Centre email notifications. | Open; no unapproved email delivery. |
| [#38](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/38) | Opt-in read-only endpoint sensor and authenticated event intake. | Open; no remote execution or endpoint mutation. |

### 19.6 Seven engineering workstreams and A–E batch crosswalk

| Workstream | Public AI | Enterprise AI | Acceptance boundary |
|---|---|---|---|
| 1. Authorization and security | #120; #562/#563/#565 | #353/#90; #428 | Every sensitive command/route must prove authenticated authority, scope, consent and denial before side effects. |
| 2. Runtime reliability | #70; #546; #564 | #20; #425 | Cancellation, bounded resources, recovery, restart and platform evidence; no unrun device tests claimed. |
| 3. Dependencies and supply chain | #173/#542 | #414; #430; #399 | Fresh Cargo-generated graphs, compatible API changes, RustSec/CodeQL/SBOM and platform CI; no suppressions/manual lock edits. |
| 4. Cross-product integration | #412; #567; #559 | #353/#90/#356/#39; #426/#427 | Versioned schema parity → loss-aware mapping → explicit handoff → authenticated intake → dual consent → atomic replay/lease → receiver authorization → signed receipts/digest verification. |
| 5. Device trust and consent | Local capability, native confirmation and receipt coverage under #120 | #20/#352/#356/#39; #425 | Device authentication is separate from human OIDC; owner consent and admin approval remain distinct; independent rollback anchor required. |
| 6. Product usability and operations | #44/#46/#67/#83/#179/#183/#419/#168 | #21/#23/#26/#35/#38/#50/#53/#65/#95/#257 | Deliver bounded, useful local/readonly features first; no synthetic data presented as live and no external action without scoped consent. |
| 7. Release governance | #45/#447 | #351 | Branch protection, exact-head CI, platform support evidence, independent review and release documentation. Human testing stays on hold. |

**A–E batch mapping**

- **A — authorization and trust:** Public #120 and Enterprise #353/#90/#356/#20/#39. Current PRs #562/#563/#565 and #425/#428 are narrow handler, test or design slices, not completion.
- **B — reliability and runtime:** Public #70/#546/#564 and Enterprise #20/#425. Keep unsupported PDF platforms fail-closed; require recovery and installed-package evidence.
- **C — dependency and supply chain:** Public #173/#542 and Enterprise #414. #430 improves audit CI; #399 remains stale. No bulk version jumps or advisory suppression.
- **D — integration and usability:** Public #412/#567/#559 and Enterprise #426/#427 plus the bounded local tools and read-only operator milestones. Product independence is mandatory; no shared runtime dependency.
- **E — release readiness and governance:** Public #45/#67/#447 and Enterprise #351. Require protected main, exact-head CI, supported-OS evidence, customer trust configuration and independent review before human testing.

### 19.7 Current CI and merge policy

- Public #562 latest observed exact-head checks: UJANI CI, CodeQL, SBOM, policy parity, security watch and installer-size audit queued/pending; Android compatibility pending; unsigned preview installer skipped by policy.
- Public #566 and #559 checks were queued; unsigned preview installer skipped by policy.
- Enterprise #428/#429/#427 checks were queued. Enterprise #425 checks were queued/in progress. Enterprise #426's latest observed runs were cancelled and must be rerun.
- No check is treated as passed based on queued, pending, cancelled or skipped status. Re-fetch exact-head checks before any merge.
- No PR in this batch is merged by this register update. Do not merge overlapping Public #562/#563/#546/#535 until the diffs are reconciled against the exact resulting main head and their exact-head CI passes.
- Preserve branches for traceability. Closing a superseded PR does not delete its branch.

### 19.8 Human/customer gates and safety holds

Customer choices still required before production Enterprise hosting: OIDC issuer/client/audience, authoritative tenant claim, group-role mapping, MFA/session policy, SCIM/lifecycle, hosting OS, KMS/HSM key custody, independently administered monotonic consent anchor, TLS/mTLS roots, allowed network destinations, data classification/residency/retention, RPO/RTO, SIEM/audit operations, device isolation profile and independent security assessor.

Use the customer's existing OIDC provider; Keycloak is only the disposable CI reference realm. No production provider is selected or configured. Keep Public and Enterprise independently buildable/installable/operable. No remote execution, Collective Defence mutation, silent model transfer, endpoint wake, self-modification or autonomous firewall/endpoint action is enabled.

Human testing remains on hold until both applications independently satisfy the agreed evidence-based 7/10 threshold and all mandatory platform, privacy, authorization, integration and deployment gates pass. This register records open work; it does not grant a release approval.


### 19.9 Exact-head workflow refresh and Public #546 checker correction — 4 December 2026

The following refresh supersedes any earlier queued/cancelled/failure snapshot in sections 18–19:

- Public #562 head `4642f5b867c94daf6533b65f6fbcd58d7e068a1a`: UJANI CI, CodeQL, SBOM, IPC manifest parity, security watch and installer-size audit queued; Android compatibility pending; unsigned preview installer skipped.
- Public #567 head `69845ebe618cf58241760b1bb9b440c79b4df6a1` and #568 head `6b452ba074195684f2b81ca816f39b434736881a`: CI, CodeQL, SBOM, security watch and installer-size checks queued; unsigned preview installers skipped.
- Public #565 head `075f3773ce3501b4f19dd148ccb9dcc338a37c26`: CI, CodeQL, SBOM, security watch and installer-size checks passed on that exact head; unsigned preview installer skipped. Its branch remains 7 commits behind main, so rebase/re-run is still required before merge.
- Public #563 head `8cca5891f008df18a5aa043d3daa218af89b0727`: policy parity, Android compatibility, SBOM, security watch and installer-size checks passed; UJANI CI and CodeQL queued; unsigned preview installer skipped. Branch still 5 commits behind main and overlaps #562/#546.
- Public #564 head `51db446e145a048821a99806d4cddc6fd3375e48`: CodeQL, SBOM, security watch, Android compatibility and installer-size checks passed; UJANI CI queued; unsigned preview installer skipped. Branch still 4 commits behind main.
- Public #546 prior head `646fcf2a4c4ffb281483a288dc81f9e925c79ea8` failed Native IPC sensitive-boundary ordering. The failure was isolated to `require_order` using `body.find(marker)` from offset zero for every marker, so a repeated `folder_import_capability_snapshot` marker always resolved to the first occurrence. This incorrectly rejected the valid pre-picker and post-picker preflight sequence.
- Public #546 now has a targeted checker fix at head `3f868a8c8d81971708e0a600458759dfc2320312`: `require_order` searches each marker after the previous match and has four unit tests covering repeated, missing, out-of-order and normal sequences. New exact-head checks are queued/pending; the earlier failure is not represented as passed. The PR still needs fresh-main reconciliation with #562/#563.
- Public #559 checks remain queued at head `87e60b6bf55fc33978608f3986df4d63046e987a`.
- Enterprise #430 head `0bc960e27893c2593a881e8a8ad24c62b8d87c15`, #426 head `307cd580581b80110dd0b5477f75754e765b360b`, #428 head `3ce78cc7560e0e9aaf00aec511bd163df62bfbed`, and #429 head `e16a419c2aff77e5bfd9ed2837dc90d6861f5e4a`: checks queued at latest refresh.
- Enterprise #425 head `f9cdc5e5006d0975a07f8352376d80874038bfa0`: CI, RustSec, SBOM, security watch and control-plane HTTP adapter checks queued; CodeQL passed. Do not infer the remaining checks passed.
- Enterprise #427 exact-head workflow lookup returned no run record at this refresh; treat validation as unknown/not evidenced, not passed.
- Enterprise #399 old head `edfab4adcd2b46f5c5459c7a39f5dd764e632d3d` has old green CI/CodeQL/RustSec/security-watch runs but remains stale/diverged; old green checks do not establish current-main compatibility.

The #546 correction changes only the source-order checker and its unit tests; it does not relax the runtime gate sequence. The expected security order remains: validate input → register/cancellation → capability preflight → local-operation gate → native picker → fresh post-picker capability preflight → bounded folder-read preflight → file traversal → receipt creation → managed execution. The repeated marker must match the second occurrence after the picker, not the first pre-picker occurrence.


### 19.10 Post-update reconciliation — 4 December 2026

- Public #568's latest register commit is `7a88d044ae242113bdbae7793662c2b29882f498`. No workflow run record was returned for that new commit at the time of this refresh; its CI state is **unknown/not yet reported**, not passed.
- Public #535 notification-metadata branch comparison is 5 commits ahead / 7 behind main. It changes `lib.rs` and adds `security_notifications.rs`; rebase and inspect the shared `lib.rs` hunk against #562 before merge. It remains metadata/preferences only, not email delivery.
- Public #546's checker correction commit `0645a93fd7889af8ea56d082f0d713e406ee0371` and unit-test commit `3f868a8c8d81971708e0a600458759dfc2320312` are on the existing PR branch. New exact-head checks were queued/pending at last poll; do not claim the earlier failure resolved until the new exact-head workflow passes.
- Public #560 is now closed as superseded by #568. Its branch is preserved; no branch deletion occurred.
- No PRs were merged in this reconciliation. The human-testing hold and all remote-execution/consent/endpoint-action safety holds remain unchanged.


### 19.11 Final inventory count and latest poll — 4 December 2026

After closing Public #560 as superseded, the current inventory is **10 open Public PRs and 7 open Enterprise PRs**. Public #568 remains the sole active register update; its latest head `2dc1fce0c26931d0f9919c892d28df6c39f7d52a` now has CI, SBOM, CodeQL, security-watch and installer-size jobs queued, with unsigned preview installers skipped by policy.

Public #546 latest head `3f868a8c8d81971708e0a600458759dfc2320312` has its new exact-head jobs queued/pending after the sequential-marker fix. Public #562 remains queued/pending. Public #563 has its policy-parity, Android, SBOM, security-watch and installer-size checks passed, with UJANI CI queued and CodeQL in progress; it still requires rebase because it is behind main and overlaps #562/#546. Public #564/#565 workflow lookup returned no current run record in the latest poll; their earlier exact-head pass evidence remains historical and does not replace a fresh-main rerun.

Enterprise #425 currently has CodeQL passed and the other exact-head jobs queued. Enterprise #426/#428/#429/#430 have their latest exact-head jobs queued. Enterprise #427 has no workflow run record returned. Treat missing records as unknown, not passed.


### 19.12 Register branch head correction

This section is the latest correction to the register's own validation record. The current #568 branch head after the inventory-count edit is `309294c1e775f289d7fa6a41fda37ca10725088d`. The workflow-run lookup returned no run records for that exact commit at the time of this update. The earlier queued statuses belonged to prior #568 heads and must not be carried forward as current-head passes. Treat the current #568 CI state as **not yet evidenced** until a fresh exact-head run is visible.


### 19.13 Final branch-head pointer

The latest #568 register branch commit is `d70124c98fee21fadb06b65f55d5331014dee8c1` (8 commits ahead, 0 behind Public main at the final comparison). The workflow-run lookup has not yet returned an exact-head record for this final documentation commit. Treat its CI as unknown/not evidenced until the host reports the exact-head run. The PR remains open for review; no merge is implied.



### 19.14 Continued exact-head review and dependency/CI reconciliation — 4 December 2026

This is a fresh refresh against Public main `36936976fcc5f3f577247d9c52bb7c9f69d7dfd2` and Enterprise main `1102e2bd8ccfbce58f937ea80d16377decf90718`. Neither default branch advanced during this pass.

#### Public AI

- #568 canonical register branch head remains `515e4337c05a248ae916aa5eedbf77625bcc3f16`, 9 commits ahead / 0 behind main. Its exact-head CI, CodeQL, SBOM, security watch and installer-size jobs are queued; unsigned preview installers are skipped by policy. The register PR remains open and unmerged.
- #562 current head `4642f5b867c94daf6533b65f6fbcd58d7e068a1a`, 3 ahead / 0 behind main. Exact-head CI, CodeQL, SBOM, IPC manifest parity, security watch and installer-size jobs are queued/pending; Android compatibility is pending; unsigned preview installer skipped.
- #563 current head `edfcb17e5adec0eea671b5a188f94e3d676bd455`, 7 ahead / 0 behind main. All exact-head jobs are queued; unsigned preview installer skipped. This is a newer head than the earlier `8cca...` record; do not carry earlier green checks forward.
- #564 current head `c2c8e609c18c80808bea958cf58f9e41b456d6cc`, 1 ahead / 0 behind main. Exact-head CI, CodeQL, SBOM, Android, security watch and installer-size jobs are queued; unsigned preview installer skipped. Its Linux-only worker change keeps unsupported platforms fail closed; it does not prove Linux seccomp enforcement on customer devices.
- #546 current head `3f868a8c8d81971708e0a600458759dfc2320312`, 9 ahead / 4 behind main. Its exact-head workflow jobs remain queued. The new unit-test file is included in the existing CI discovery command `python3 -m unittest discover -s scripts -p 'test_*.py' -v`; this establishes that CI will discover the tests, not that they have passed. The PR overlaps #562/#563 in the native IPC checker. Do not merge or rebase blindly; reconcile its checker changes against the resulting main after the earlier security PRs are settled.
- Review of #562's changed document workflow confirms local-only mode rejection and capability/operation/task-graph preflight now precede receipt reservation and task-engine dispatch. The active-task registration has an RAII guard, so early preflight returns drop the registration rather than leaving an active-task entry. This remains static code review; exact-head CI and runtime denial-before-side-effect tests are still required.
- Review of #546 confirms analysis-only folder import uses the lightweight selected-folder capability snapshot; explicitly selected model-backed summarization uses the bounded full snapshot and derives Ollama availability from that same snapshot. The post-picker snapshot is refreshed before traversal. Its repeated-marker checker fix is a test/guard correction, not proof of handler runtime authorization.
- No Public PR was merged during this refresh. #120 remains open because the full command-by-command runtime authorization and alternate-entry-point audit is not complete. #70 remains gated by worker cancellation/recovery and platform-specific isolation evidence.

#### Enterprise AI

- #425 current head `f9cdc5e5006d0975a07f8352376d80874038bfa0`: CodeQL passed; Enterprise CI, RustSec, SBOM, security watch and control-plane HTTP adapter checks are queued. Its new test covers route/action substitution and request-body substitution for renew/release, and asserts reservation counters/revision remain unchanged after rejected requests. No production HTTP listener or dispatch is added.
- #430 current head `0bc960e27893c2593a881e8a8ad24c62b8d87c15`: Enterprise CI, CodeQL, SBOM, RustSec and security-watch jobs are queued. The workflow pins cargo-audit 0.23.0 and audits both root and customer-hosted control-plane lockfiles. This is improved audit coverage, not a remediation of the known `zbus_names`, `zvariant`, `zvariant_derive` or yanked `pin-project-lite` dependency warnings; #414 remains open until the graph is safely resolved and cross-platform behavior is validated.
- #353 remains blocked on the customer-hosted authenticated principal-to-tenant service boundary and actual customer OIDC configuration. #356 remains blocked on an independently administered monotonic consent checkpoint provider and its recovery/rollback implementation. Do not invent provider, keys, trust roots or deployment acceptance.
- No Enterprise PR was merged during this refresh. #399 remains stale/diverged and must not be merged.

#### Safety and release gates

- All statuses above are tied to the exact listed PR heads. Queued/pending is not a pass; historical green runs on earlier heads are not current evidence.
- Preserve PR branches. Do not merge overlapping Public #562/#563/#546/#535 without fresh diff reconciliation and exact-head passing checks.
- Keep remote execution, Worker/Partner fleet dispatch, Collective Defence mutation, silent model transfer, endpoint wake, autonomous endpoint/firewall actions and self-modification disabled.
- Human testing remains on hold until both products independently satisfy the agreed evidence-based 7/10 threshold and mandatory platform, privacy, authorization, integration and deployment gates.


### 19.15 Continued score-blocker implementation — 4 December 2026

#### Enterprise lease-control negative coverage

- Extended Enterprise PR #425 on branch `test/lease-control-route-body-binding-20261204` with commit `584a2071772a4d5ff616a2fbb479d1d1a1b3b85f`.
- Added oversized request-body rejection tests for both lease renewal and release. The test passes a body larger than `MAX_DEVICE_REQUEST_BODY_BYTES` and asserts the operation returns `RequestBodyTooLarge` before any reservation change.
- Added trusted-context mismatch tests for tenant ID, workload ID and manifest digest. Each must return `RequestBindingMismatch` before reservation mutation.
- Both test groups assert active jobs, reserved CPU, reserved memory and the device reservation revision remain unchanged.
- The PR now contains the original route/body digest substitution tests plus these two additional negative-test groups. It is 2 commits ahead / 0 behind Enterprise main. Exact-head CI, CodeQL, SBOM, RustSec, security watch and HTTP-adapter checks are queued; no pass is claimed.
- This is policy-service test coverage only. It does not implement the customer-hosted HTTP/OIDC principal-to-tenant service in #353 or the external monotonic consent anchor in #356. No listener, provider selection, dispatch or remote execution was added.

#### Public AI authorization and runtime

- Added an explicit progress comment to #120: the command classification map and source-order checker are not runtime authorization proof. #120 remains open pending handler-by-handler denial-before-side-effect review and receipt coverage.
- Reviewed Public #562: local-only mode rejection, capability discovery, local operation authorization and task-graph preflight are now moved before receipt reservation and task-engine dispatch. The active-task RAII guard removes registrations on early return/cancellation.
- Reviewed Public #546: analysis-only folder imports avoid unnecessary model-runtime probes; model-backed imports derive Ollama availability from the already validated capability snapshot and refresh that snapshot after the native picker. Its branch remains 4 commits behind main and overlaps #562/#563 in the checker; do not merge blindly.
- No Public or Enterprise PR was merged during this continuation. The human-testing hold and remote-execution safety gates remain unchanged.


## 19.16 — Public #562 exact-head CI failure and correction (4 December 2026)

- Public #562 exact-head run at prior head `4642f5b867c94daf6533b65f6fbcd58d7e068a1a` failed in `scripts/check_native_ipc_sensitive_boundaries.py` at line 420 with a Python `SyntaxError: unterminated string literal`.
- The preceding registration/policy/manifest parity step passed: 45 default handlers, 45 policies, 45 manifest entries; 7 peer-preview handlers/policies/manifest entries.
- Restored the complete checker from the prior branch commit and corrected the malformed adjacent string literal.
- Corrective commit: `dce00a0ce49006643dcf9535813d57f69b319b75`.
- Current #562 comparison: 5 commits ahead / 0 behind Public main. New exact-head checks are queued/pending; the syntax fix is not yet validated by CI. PR remains draft/open.
- No merge. Continue only after exact-head Python boundary check, Rust/platform/security checks and independent review complete.

## 19.17 — Public #120 handler audit status

- #120 remains open and is the governing authorization blocker.
- Main's global invoke hook checks trusted window/origin, explicit command classification, unknown-command rejection and peer-preview feature/build gating. It is a first-layer IPC boundary, not a per-command capability/consent authorization mechanism.
- #562's diff corrects a concrete mainline gap in `execute_document_workflow`: local-only mode rejection, capability snapshot, `require_local_operation` and fixed task-graph preflight are moved before receipt reservation/managed execution.
- #562 adds static source-order guards for six module commands (duplicate, large and recent file scans; local search; reminders; search-cache settings). These checks are not behavioral denial-before-side-effect proof.
- Remaining #120 acceptance work: runtime negative tests for missing/stale/corrupt policy and denied consent before effects; review all 45 registered commands and alternate entry points; verify persistent-state receipts; independently review.
- Do not close #120 based on classification, parity or source-order checks alone.

## 19.18 — Enterprise #414 dependency audit reconciliation (4 December 2026)

- Enterprise #430's exact-head RustSec workflow completed successfully and audited both root and `apps/control-plane/Cargo.lock`.
- Current root and control-plane lockfiles both resolve `pin-project-lite 0.2.19`; the previously recorded application-lockfile yanked `0.2.18` is no longer present. The cargo-audit tool installation itself emitted a separate warning for its own temporary `pin-project-lite 0.2.17` dependency; do not misattribute that to the application lockfiles.
- Both application graphs still report three allowed informational/unmaintained advisories: RUSTSEC-2026-0370 (`zvariant`), RUSTSEC-2026-0371 (`zbus_names`) and RUSTSEC-2026-0372 (`zvariant_derive`), through `keyring 3.6.3 -> secret-service 4.0.0 -> zbus 4.4.0`.
- A simple `keyring 4.2.0` default-feature upgrade does not prove removal: its default Secret Service integration still uses a zbus 5 backend, which is also affected by the standalone-crate retirement advisories. Preferred remediation is a reviewed platform-store migration or an upstream backend on zbus 6, preserving existing credential identity and fail-closed semantics.
- #414 remains open. Do not suppress advisories or blindly upgrade.

## 19.19 — Enterprise #425 latest exact-head status

- Head `584a2071772a4d5ff616a2fbb479d1d1a1b3b85f` adds oversize-body and trusted tenant/workload/manifest mismatch negative tests; each asserts reservation/active-job invariants remain unchanged.
- All six exact-head workflows (RustSec, control-plane adapter, SBOM, CodeQL, security watch and Enterprise CI) were still queued at latest poll. No pass claimed; no listener, OIDC provider, dispatch or remote execution added.


## 19.20 — Enterprise #425 release-route trusted-context negative tests (4 December 2026)

- Extended the existing trusted tenant/workload/manifest mismatch test to the lease release route as well as renewal.
- Release requests with a valid device signature but mismatched tenant, workload or manifest are rejected before mutation.
- The test asserts active jobs, CPU/RAM reservations and reservation revision remain unchanged after the negative cases.
- Commit: `6e4faac866a01bdbb0264b0f278c3573dcc277ef`.
- New exact-head RustSec, control-plane adapter, SBOM, CI, CodeQL and security-watch workflows are pending/queued. No pass claimed. This remains policy-service coverage and does not implement OIDC or a production HTTP identity boundary.


## 19.21 — CI audit: Public #562 stale receipt-order guard (4 December 2026)

- The first corrected #562 exact-head CI run passed Native IPC policy/manifest parity, Public SBOM and security-watch, but the aggregate CI's `check_sensitive_command_receipts.py` step failed because its `execute_document_workflow` expected-marker order was stale: it expected a capability snapshot after `run_managed_task_registered` and used the old `task_token` identifier.
- Reviewed the actual handler: validation -> active-task registration -> cancellation check -> capability snapshot -> second cancellation check -> `require_local_operation` -> fixed task-graph preflight -> metadata receipt context -> managed execution.
- Corrected the source-order guard to match this actual safety sequence and added an explicit second cancellation-check marker after capability discovery.
- Commits: initial correction `cb6f223ba0277faf32b7853bddaacd1308a53b67`; tightened cancellation recheck `a34b063576eee05c45b812d5634e25350b86b2ca`.
- The new exact-head workflows at `a34b063...` were pending/queued at latest poll. The checker correction is not yet CI-verified. This is a checker defect, not evidence that the handler was executing in the wrong order.

## 19.22 — CI audit: Enterprise #425 Rust formatting failure (4 December 2026)

- Exact-head HTTP adapter workflow for `6e4faac866a01bdbb0264b0f278c3573dcc277ef` failed at `cargo fmt --manifest-path apps/control-plane/Cargo.toml --all -- --check`, reporting formatting differences in the recently added lease tests. The failure occurred before Rust test execution; do not describe the test cases as compiled or passed.
- Applied rustfmt-equivalent line wrapping and test spacing corrections in commits `ae68db79048619a07125a390474b457407157f06` and `4c87b359f5f0dc3ec75d894ad31edba8957a98cc`.
- Latest #425 head is `4c87b359...`, 5 commits ahead / 0 behind Enterprise main. The connector returned no workflow-run records or commit status for this latest SHA at latest poll; exact-head validation remains unknown, not passed.
- No merge. Next required evidence: formatting check, policy crate compilation/tests, HTTP adapter tests, RustSec, SBOM, CodeQL and security-watch.


## 19.23 — Enterprise #425 syntax audit correction (4 December 2026)

- The first formatting correction removed the rustfmt differences but a subsequent exact-head workflow then exposed a missing `()` in the new test declaration `oversized_lease_bodies_are_rejected_before_reservation_mutation`; Rust could not parse the module. This was a real introduced source defect, not an infrastructure failure.
- Restored the test declaration in commit `39bf1cf410768975700e04f12cbb395d192d94e6`.
- Current PR #425 head: `39bf1cf...`, 6 commits ahead / 0 behind Enterprise main.
- New exact-head Enterprise CI, HTTP adapter, RustSec, SBOM, CodeQL and security-watch workflows have been created and were pending/in progress at latest poll. No compile, formatting or test pass is claimed yet.
- Required next audit: ensure `cargo fmt --check` passes, then verify the new policy tests compile and execute. Keep PR open and do not merge until all required checks pass.

## 19.24 — Current independent release gate status

- Public #562 latest head `a34b063576eee05c45b812d5634e25350b86b2ca`: IPC policy/manifest parity and security-change watch passed; aggregate Public CI, CodeQL, SBOM, Android and installer-size workflows remain queued/in progress. Previous aggregate CI failed only at the stale receipt-order checker after 77 Python tests had passed; checker has now been corrected but awaits rerun.
- Enterprise #425 latest head `39bf1cf410768975700e04f12cbb395d192d94e6`: new exact-head checks pending/in progress. Previous HTTP adapter attempt failed first at formatting and then at Rust parsing; both corrective commits are present, but no green exact-head run yet.
- These PRs are not merge-ready. No product release gate or 7/10 human-testing gate has been met.


## 19.25 — Public #564 integrated after exact-head review (4 December 2026)

- Reviewed the complete #564 patch in `apps/desktop/src-tauri/src/task_engine.rs`: Linux retains the bounded PDF sidecar, resource limits and seccomp filter; Android remains explicitly unavailable; Windows/macOS now use the fail-closed unsupported-platform stub rather than the prior unverified worker sandbox paths.
- Confirmed PR was open, non-draft, mergeable, 1 commit ahead / 0 behind main, and exact-head checks were green: aggregate CI, CodeQL, Android compatibility, SBOM, installer-size audit and security-change watch. Unsigned preview installers were skipped by repository policy.
- Squash merged PR #564 with expected head `c2c8e609c18c80808bea958cf58f9e41b456d6cc`.
- Merge commit / new Public main SHA: `4f5e7609bb117bc4dc8d1599f3093bcde7ad2fa8`.
- The merge intentionally removes PDF extraction on Windows/macOS until equivalent filesystem-and-network isolation is independently verified. This is a capability reduction in favor of fail-closed behavior, not proof of OS-level isolation for the entire application.
- After merge, open Public branches require reconciliation: #562 7 ahead / 1 behind; #563 7 ahead / 1 behind; #546 9 ahead / 5 behind; canonical register #568 15 ahead / 1 behind. No automatic rebase or further merge was attempted. #546 additionally overlaps #562 in the IPC checker and remains a sequencing risk.
- Main-branch CI for the merge commit has no workflow-run record at latest poll; PR checks passed, but post-merge main validation is still to be observed.


## 19.26 — Current blocker and integration decision pass (4 December 2026)

### Public AI

- Public main after #564 remains `4f5e7609bb117bc4dc8d1599f3093bcde7ad2fa8`; post-merge UJANI CI, CodeQL and SBOM passed.
- #562 exact head `a34b063576eee05c45b812d5634e25350b86b2ca`: aggregate CI, CodeQL, SBOM, installer-size, Android compatibility, IPC parity and security-watch passed. It remains draft; the source-order guards are not behavioral authorization proof and do not close #120.
- #546 exact head `166b501c39dadf7de4a3b62b6b6dd49fde2bb5e1`: stale Rust/Python checks corrected to recognize the conditional capability-snapshot helper. Latest observed run has frontend audit, workflow lint, Ubuntu native tests, Android compatibility, parity and SBOM passed; Windows/macOS native tests were in progress; Rust audit, core tests, clippy and frontend build queued. Compare to main: 11 ahead / 5 behind. It touches `lib.rs` and security-checker files shared with #562/#563; do not merge or blindly rebase.
- #563 exact head `65be056f4bcb98ff07ac7499b5702b62efce85cc`: history receipt checker now inspects the first reservation. Latest observed run has Rust lint, Rust dependency audit, frontend build, Android compatibility, parity, SBOM and security-watch passed; Ubuntu/Windows native tests were in progress and macOS, workflow lint, frontend audit and Rust core tests queued. Compare to main: 8 ahead / 1 behind. It overlaps #546/#562 in `lib.rs` and shared security checkers; reconcile deliberately.
- #120 remains open: 45 default Tauri commands require handler-by-handler proof of authorization/denial before side effects; static inventories/parity are not proof. #70 remains open: installed-package/device responsiveness and recovery evidence unavailable; do not invent a freeze root cause. #70 issue comment records the Windows/macOS fail-closed PDF limitation and Android unavailability.

### Enterprise AI

- #425 merged at `3603647dfc909aac71edf658311afbb3b99381f1`; post-merge Enterprise CI, HTTP adapter, CodeQL, SBOM and Rust dependency audit passed.
- New draft PR #431, branch `security/consent-anchor-port-contract-20261204`, head `c8545b56930276da8ee88ab8d8884f31dc05404e`: adds a transport-independent, tenant-scoped compare-and-append contract, structural receipt binding, separate receipt-verifier port and deterministic fake tests for idempotency, conflicting retries, stale predecessors, sequence gaps/forks and tenant isolation. No production provider, DB state machine, key or trust root is included. CI/status not yet observed at register update time; no readiness uplift.
- #353 remains open: no customer-selected OIDC provider or deployed identity adapter exists. The next implementation must derive tenant/role only from a verified server-side principal and bind it to a bounded service-owned transaction; no caller-supplied header/URL/JSON tenant authority.
- #356 remains open: PR #431 is only a contract/test seam. A separately administered linearizable anchor provider, signed verifiable receipts, pending-anchor state machine, recovery protocol and failure-injection tests remain required. #353 is a prerequisite.

### Integration policy

- Do not merge Public #546/#563/#562 while behind main or while shared-file overlap is unresolved. Their successful checks must be observed on the final reconciled exact head.
- Do not merge #431 until its control-plane crate tests and formatting run on the exact PR head. The fake is test-only and must never become production authority.
- No remote execution, lease dispatch, Collective Defence mutation, silent model/resource action, or production consent authority is enabled by this batch.


## 19.27 — Enterprise host-boundary contracts opened (4 December 2026)

- Draft PR #431, head `c8545b56930276da8ee88ab8d8884f31dc05404e`, adds `apps/control-plane/src/consent_anchor.rs`: bounded tenant-scoped checkpoint contract, predecessor compare-and-append semantics, idempotency/fork rules, structural receipt binding, separate receipt-verifier port, and deterministic fake tests. It is not a provider, does not sign/verify production receipts, and does not implement the pending-anchor DB state machine or recovery. Keep #356 open.
- Draft PR #432, head `e87b84a4558aaf331ccd4b9d1b2c4dbfdd16162f`, adds `apps/control-plane/src/authenticated_principal.rs`: server-side verifier port, private verified-principal type, issuer/audience and membership/account/authentication-policy/lifetime gates, plus allow-listed tenant-transaction port and fail-closed postcondition checks. It is not an OIDC/JWT/JWKS adapter, membership service, PostgreSQL adapter, connection pool or deployment. Keep #353 open.
- Both PRs are isolated on separate branches from Enterprise main `3603647dfc909aac71edf658311afbb3b99381f1`; both are draft. #431 workflows were queued; #432 workflow runs had not yet appeared at last poll. Neither is validated or integrated. The local execution container has no Rust toolchain, so compile/test evidence must come from GitHub Actions exact-head runs.
- The root Enterprise workspace currently contains only the policy crate; the control-plane adapter is a separate Cargo package with its own lockfile. The dedicated control-plane HTTP adapter workflow must run for these PRs and must include `cargo fmt --manifest-path apps/control-plane/Cargo.toml -- --check`, `cargo test --manifest-path apps/control-plane/Cargo.toml --locked` and clippy. If the workflow is not triggered by these PRs, add explicit CI coverage before merge; do not treat the root workspace tests as coverage for this package.


## 20. 4 December 2026 — next engineering batch, hardening and exact-head CI reconciliation

### 20.1 Work completed in this batch

- Enterprise [#430](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/430) was merged after its exact-head workflow set completed successfully. Squash merge: `8782232052bbdaed334edcd33b5adbcf7730017a`. The dependency-audit workflow now pins cargo-audit 0.23.0 and audits both `Cargo.lock` and `apps/control-plane/Cargo.lock`. This improves coverage; it does not resolve the remaining zbus/keyring RustSec warnings.
- Enterprise [#433](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/433) consolidates the latest #431 consent-anchor contract and #432 verified-principal/tenant-transaction boundary on fresh main after #430. Current head `79be8088c704003af1d6b988c9c0d6d7a346b59d`. Includes duplicate-import cleanup, checked sequence arithmetic and terminal-sequence regression, role-based tenant operation gates, no user-principal anchor-completion operation, oversized-assertion rejection before invoking the identity adapter, non-empty/bounded issuer-audience configuration and claim checks, receipt metadata-bound regression cases, and an opaque `VerifiedAnchorReceipt` returned only after structural binding plus configured cryptographic verification. The helper does not mutate local consent or lease authority. Exact-head CI must be observed after the latest changes. Old #431/#432 drafts are superseded and should be closed only after #433's exact-head workflows pass. This remains contract/test-fake work, not production OIDC/JWKS, PostgreSQL or external-anchor integration.
- Public [#562](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/562) now includes the exact Fortress/Smart-only document workflow helper, rejection regressions for Worker/Partner/Cloud/unknown/case variants, and matching command-map/checker updates at head `a79b1a2c507af5fa106256c7b59facbcb13ba087`; exact-head CI is in progress. Public [#563](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/563) head `65be056f4bcb98ff07ac7499b5702b62efce85cc` has completed its exact-head workflows successfully. They still overlap in `lib.rs` and checker surfaces and must be reconciled sequentially before merge. Unsigned preview installer jobs were skipped, not passed. These checks validate CI paths, not installed-app behaviour or complete #120 authorization.
- Public [#546](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/546) remains behind/diverged from current main (11 commits ahead, 4 behind at the last comparison) and overlaps #562/#563 checker files. Do not merge until the folder-import performance change is rebased and reconciled after those security slices.

### 20.2 CI failure and corrective loop

The original Enterprise #431 exact-head control-plane workflow exposed Rust E0382 in the new sequence-exhaustion regression (partial move of `terminal.position`, then reuse of `terminal`). The exact job log was inspected and the test corrected with `terminal.position.clone()`. The earlier #432 workflow also exposed a rustfmt-only line-wrap failure, which was corrected before consolidation. Fresh-main PR #433 carries both corrections plus the additional receipt-bounds and oversized-assertion regressions; its current exact-head workflow set is pending. Do not mark #433 green until control-plane formatting/tests, main CI, CodeQL, SBOM and dependency-audit workflows all complete successfully.

### 20.3 Current engineering blockers and next order

1. Public #120: complete the registered-command and module-command authorization matrix, then implement behavioral denial-before-side-effect coverage for every sensitive route. Static source-order checks are supplementary only.
2. Public #70: no safe root-cause code change can be claimed without the missing reproducible freeze trace. Preserve the NOT RUN / unsupported platform status; do not infer a fix from hosted CI.
3. Public #546: rebase/port its bounded folder-import probe optimization onto the post-security mainline and reconcile checker changes; do not reuse the stale branch head.
4. Enterprise #431: finish the contract/fake hardening and CI; next production step remains a customer-administered provider with atomic compare-and-append, independently verified signatures, key rotation/revocation and recovery.
5. Enterprise #432: finish role/tenant contract hardening and CI; next production step remains a real customer OIDC verifier plus a cancellation-safe database transaction implementation deriving tenant context only from VerifiedPrincipal.
6. Enterprise #353/#356: integrate the actual identity and external anchor adapters only after customer provider and trust-root decisions are configured. No production consent or lease authority is enabled.
7. Dependency hardening: Enterprise #430 is now merged; the keyring/zbus path still requires a separately reviewed platform migration. Do not suppress advisories or use an unverified major-version bump.

### 20.4 Safety and release status

No manual/physical device testing was performed in this batch. CI workflow execution is reported separately and must not be described as human testing. Public #70's installed-package and platform probes remain NOT RUN / Unknown. No production OIDC provider, PostgreSQL transaction adapter, external monotonic anchor, remote execution, workload dispatch, or Collective Defence mutation has been enabled. Public and Enterprise remain independently operable product boundaries. The user’s hold remains: no human testing or release-ready claim until both applications independently reach the evidence-based 7/10 threshold and all mandatory platform/security/integration gates are satisfied.


## 20. 5 December 2026 — closed-PR successor audit and current engineering pass

This addendum supersedes conflicting 4 December status snapshots above. Exact repository main heads at inspection:
- Public AI: `285b9b751615312f9771e20973de10b37bf97765`.
- Enterprise AI: `af51b2e5bd23ffc4b83acc43f847fc47a51dc1fa`.

### 20.1 Closed-but-unmerged PR reconciliation

| Repository / PR | Why closed without merge | Successor / disposition | Current evidence |
|---|---|---|---|
| Public #129 (document/PDF progress) | Historical implementation PR was closed; its implementation was not present on current main. | Replaced by fresh-main Public #582. Historical #129 remains closed as duplicate. | Current main task engine had no progress callback. #582 adds document/PDF stage progress using existing `ujani-task-progress` events. Exact-head CI pending. |
| Public #138 (model/runtime inventory plus progress) | Stacked branch included old inventory-v1 code, progress changes and folder-walker dependencies; it was closed without merging. | Do not revive wholesale. Current main has separate `model_inventory` and `model_inventory_v2` producers. Progress-only gap is handled by #582. | Main `lib.rs` registers both inventory modules and App.tsx presents inventory-v2. Runtime inventory is local/read-only; it does not authorize execution or transmit private data. |
| Public #140 / #142 (shared filesystem walker) | Historical stale/stacked walker branches closed unmerged; do not revive either branch. | Superseded by Public [#441](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/441), merged 26 Nov 2026 as `962c43a7e0417c23017f0931adba7859cedf896a`. | #441 pins selected-root/descendant directory handles, enumerates relative to capabilities, binds file identity across scan/reopen, and passed focused root/descendant race tests on Ubuntu/macOS/Windows plus native CI. Current main is 92 commits ahead of the merge with zero behind. #408 is closed; independent review of native handle semantics and physical-device verification remain release evidence gates. |
| Enterprise #132 (durable device revocation restart test) | Stale branch would overwrite newer durable trust/worker-admission and migration changes. | Consolidated into Enterprise #142, which is merged. Do not reopen #132. | #142 merge commit `c9395194c9afc95866496e4219ce681af7af43a0`; includes durable trust registry, restart/revocation, tenant-scoped replay-protected telemetry, transaction rollback and concurrency coverage. Production device signature verification and external monotonic anchor remain absent. |
| Enterprise #399 (AES-GCM migration) | Still open, draft and non-mergeable; stale branch has old `rand 0.8` lock graph while main uses `rand 0.10`. Its API patch is not a current-main migration. | Request Dependabot recreation; retain old PR until a fresh replacement exists. Do not manually transplant Cargo.lock. | Current main still uses aes-gcm 0.10 and `Nonce::from_slice`; migration must update API and regenerate the lockfile with Cargo. Exact-head key envelope, corruption, rotation/recovery, platform keyring and RustSec checks required. |
| Enterprise #434 (integration contract integrity) | Not closed; remains open and mergeable. | Ready for substantive review; no merge made. | Exact head `73821df01f1a2d552bef7dc78928eb1330d8a834`: Enterprise CI, CodeQL, SBOM, RustSec and security-watch passed. This proves schema/document integrity only, not live runtime interoperability. |

### 20.2 New Public implementation — document/PDF progress

Public PR [#582](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/582), branch `fix/document-pdf-progress-current-main-20261205`, latest head `7b124485ad9b087650d2371fbd00dca50202be58`:
- Emits bounded progress during document validation, analysis, chunk summarisation, final synthesis and optional local translation.
- Emits PDF extraction and summarisation progress, mapping PDF summary percentages so they do not move backwards after extraction.
- Reuses the existing task ID and UI event; stage text contains no prompt, document body, local path or credentials.
- Keeps folder-import per-file behavior intact with a no-op progress callback.
- Adds pure regression tests for monotonic/bounded document-section and PDF-summary percentage mapping; PDF summarisation progress is mapped after extraction so it cannot move backwards.

Exact-head workflow snapshot: native IPC parity and security-watch passed; Public CI, CodeQL, SBOM, Android compatibility, filesystem race tests and installer-size audit were queued/pending at the time of this addendum. Unsigned preview installer workflow was skipped by design. Do not merge until every required exact-head check completes successfully and code review resolves findings. Physical-device testing remains outstanding.

Historical Public #129 is closed as duplicate of #582. Public #138 is retained for history; its inventory-v1 portion is superseded by current v2 code and its progress portion by #582.

### 20.3 Enterprise #399 and coordinated keyring remediation

Enterprise #399 received a Dependabot recreate request, but no replacement PR/head had appeared at this inspection. The original branch remains draft/non-mergeable. Issue [Enterprise #414](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/414) and [Public #542](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/542) remain open for coordinated keyring/Secret Service RustSec remediation. Do not equate a successful audit workflow with a clean dependency graph: the audit can report allowed unmaintained-package warnings. No blanket advisory suppression is permitted. The keyring provider code exists, but actual platform credential-store behavior and external KMS/HSM custody remain deployment/device validation gates.

### 20.4 Updated shared priority order

1. **Public P0:** finish native IPC handler authorization with denial-before-side-effect behavior tests; retain #120 open.
2. **Public P0:** obtain independent security review and installed-device evidence for the merged #441 handle-relative filesystem walker; separately retain #70 PDF/UI freeze, recovery and platform-isolation gates.
3. **Public P0:** verify #582 exact-head CI and installed-device progress/cancellation behavior.
4. **Public P0:** complete real Ollama model inventory → explicit user choice → selected-model inference, with stale/unknown/resource mismatch tests. Inventory v2 schema/producer is present; do not claim complete user workflow without device evidence.
5. **Enterprise P0:** finish authenticated device-agent signature verification and server-derived tenant context; PR #142 is persistence/policy foundation only.
6. **Enterprise P0:** implement dual-consent withdrawal/revocation as an atomic authenticated service lifecycle, including race and crash recovery.
7. **Enterprise P0:** connect replay-protected telemetry and transactional leases to a real authenticated adapter; keep remote execution disabled.
8. **Enterprise P0:** implement customer-controlled external monotonic anchor and validate protected key lifecycle; OS keyring adapter is not KMS/HSM.
9. **Both P1:** resolve coordinated RustSec/keyring advisories and AES-GCM migration using current-main Cargo-generated lockfiles and cross-platform tests.
10. **Both P1:** complete service-backed model inventory integration, platform packaging, recovery and device verification.

### 20.5 Release and evidence gates

Public main exact SHA `285b9b751615312f9771e20973de10b37bf97765`: CI, CodeQL and SBOM passed in recorded main runs. This does not satisfy installed-package, PDF/Ollama end-to-end, Windows/macOS PDF isolation, filesystem race or signing gates. Public remains not release-candidate ready.

Enterprise main exact SHA `af51b2e5bd23ffc4b83acc43f847fc47a51dc1fa`: CodeQL, SBOM, RustSec and customer-hosted adapter audit passed; Enterprise CI failed because its macOS job was cancelled. PR #434 has a separate fully passing exact-head matrix. Enterprise remains not production-ready for remote worker execution.

No physical-device, customer deployment, production IdP, KMS/HSM, rollback/restore or independent penetration-test result is claimed. No release is authorised. Remote execution remains disabled.


### 20.6 Public selected-folder TOCTOU successor verified

The historical Public #140/#142 shared-walker branches were closed unmerged, but the requirement was not abandoned. Public PR [#441](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/441) subsequently implemented the capability-based pinned-directory walker and merged as `962c43a7e0417c23017f0931adba7859cedf896a`. Exact-head workflow runs on the final branch included focused handle-race tests `45760097359` (Ubuntu, macOS, Windows), full CI `45760097362`, installer-size audit `45760097314`, CodeQL `45760097315`, Android compatibility `45760097317`, and security-watch `45760097463`; unsigned preview installers were skipped. Current Public main `285b9b751615312f9771e20973de10b37bf97765` is 92 commits ahead and zero behind the merge commit, and current `folder_import.rs` uses the shared walker plus identity-checked reopen before reading. Public #408 is closed. Remaining evidence: independent security review of Unix/Windows native handle semantics and installed-device verification. Do not recreate this implementation or treat PDF isolation as solved by it.


### 20.7 Canonical register PR ancestry cleanup — 5 December 2026

The earlier register PR [#568](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/568) was based on Public main `36936976fcc5f3f577247d9c52bb7c9f69d7dfd2`, which is stale relative to current main `285b9b751615312f9771e20973de10b37bf97765`. Its useful sections 18–20 have been ported onto a single fresh-main branch in PR [#583](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/583), based directly on current main. PR #568 is closed as superseded; do not merge its stale branch. PR #583 remains documentation-only and requires its own exact-head CI/review before merge.


### 20.8 Enterprise main macOS CI retry completed — 5 December 2026

Enterprise main `af51b2e5bd23ffc4b83acc43f847fc47a51dc1fa` initially had a cancelled macOS job in CI run `47357894441`. The specific cancelled job `145127230227` (Enterprise policy tests, macos-latest) was rerun successfully. The original run now reports completed/success; Ubuntu, Windows, PostgreSQL 16/17 and the rerun macOS policy tests all passed. Enterprise main CodeQL `47357894437`, SBOM `47357894459`, Rust dependency audit `47357894552`, and customer-hosted control-plane adapter audit `47357894446` also passed. This removes the earlier macOS-cancelled CI blocker for this exact main SHA, but does not establish physical-device, production OIDC/KMS/HSM, remote execution, or deployment readiness.


### 20.9 Enterprise control-plane identity, consent and operational evidence — 5 December 2026

Enterprise main remains `af51b2e5bd23ffc4b83acc43f847fc47a51dc1fa`. The current control-plane work is split into five reviewable PRs; none is merged and no production deployment is claimed.

| PR | Exact head (5 Dec snapshot) | Scope | Evidence / remaining gate |
|---|---|---|---|
| [Enterprise #435](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/435) | `46c3a1e5fbcb0e82207e2fccd468c1a9f6344719` | Opt-in bounded authenticated model-task-match HTTP adapter. | Exact-head Enterprise CI, PostgreSQL 16/17, adapter tests, CodeQL, SBOM, RustSec and security watch all passed. Independent review and deployment integrations remain. |
| [Enterprise #436](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/436) | `0b1536c178bb98ad25d48b47d90fc3620b1bab7b` | Read-only operator-console task-match workflow, strict response identity/freshness/evidence validation and stale-request cancellation. | Exact-head Enterprise CI, CodeQL, SBOM, RustSec and security watch passed. Stacked on #435; its base dependency must be merged/reconciled first. |
| [Enterprise #437](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/437) | `eb2919d7c81d3c4b7e5a6efa72e7dba5aefd24cd` | Verified IdP issuer+subject to authoritative membership lookup, server-side tenant/role mapping, OS-CSPRNG nonce contract and protected OperatorSession key-provider bridge. | Exact-head cross-platform Enterprise CI, PostgreSQL 16/17, isolated control-plane tests/dependency audit, SBOM, RustSec and security watch passed; CodeQL was still running at this snapshot. No production OIDC/JWKS verifier, PostgreSQL membership repository or configured customer KMS/HSM provider. |
| [Enterprise #438](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/438) | `42bef49bf728e1fbd37d11aa49766bdbb0c19994` | Administrator-only pending-consent checkpoint coordinator; external compare-and-append, receipt verification, then local anchored-state commit; includes idempotent retry after local commit failure. | Exact-head cross-platform Enterprise CI, PostgreSQL 16/17, isolated control-plane tests/dependency audit, SBOM and security watch passed; CodeQL/RustSec were still running at this snapshot. No production anchor provider, PostgreSQL checkpoint store or restore/rollback drill. |
| [Enterprise #439](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/439) | `f618fb784b89e866d7148996b417b76b71b04ce6` | Structured fail-closed operational evidence manifest and customer pilot gate. | Enterprise Linux/macOS/Windows and PostgreSQL 16/17 CI, SBOM, RustSec and security watch passed; CodeQL was still running at this snapshot. The validator checks structure/freshness only; independent artifact authenticity verification and customer sign-off remain required. |

**Outstanding Enterprise production gates:** concrete PostgreSQL tenant repository and cancellation-safe transaction adapter; production OIDC/JWKS and multi-tenant membership lifecycle; durable production audit writer; customer KMS/HSM/TPM key custody and rotation/revocation/recovery; separately administered monotonic anchor provider and local checkpoint persistence; HTTPS listener/composition root, health/readiness and monitoring; backup/restore and incident-response drills; independent security review and customer-lab validation.

PR #435/#436 are the first task-match transport/UI integration slices; #437/#438/#439 add identity/session, consent-anchor orchestration and operational evidence contracts. All five PRs remain unmerged pending exact-head completion and independent review. CodeRabbit review is in progress or rate-limited on some new PRs; no independent human approval is recorded.

Remote execution, lease dispatch, consent-dependent authority and Collective Defence remain disabled. The control plane remains pre-alpha and customer-hosted deployment is not integration-verified or release-ready. No physical device, production IdP, KMS/HSM, external anchor, customer backup/restore or live fleet evidence is claimed.


### 20.10 Enterprise control-plane exact-head recheck — 5 December 2026, 08:10 IST

This supersedes the status snapshot in 20.9. Enterprise main remains `af51b2e5bd23ffc4b83acc43f847fc47a51dc1fa`. These PRs remain unmerged; checks below refer to the exact heads shown.

| PR | Exact head | Current exact-head checks | State / dependency |
|---|---|---|---|
| [#435 HTTP adapter](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/435) | `46c3a1e5fbcb0e82207e2fccd468c1a9f6344719` | Enterprise CI, PostgreSQL 16/17, control-plane HTTP tests/dependency audit, CodeQL, SBOM, RustSec, security watch all passed. | Ready for review; no merge. |
| [#436 operator console](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/436) | `0b1536c178bb98ad25d48b47d90fc3620b1bab7b` | Enterprise CI, CodeQL, SBOM, RustSec and security watch all passed. | Stacked on #435; no merge until base is reviewed and reconciled. |
| [#437 identity and protected sessions](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/437) | `57ff160c438743b3114d9edd165e42d711b30676` | Enterprise CI, PostgreSQL 16/17, control-plane adapter tests/dependency audit, CodeQL, SBOM, RustSec, security watch and device-authority lease-revocation regression all passed. | Ready for review; no merge. Includes OS-CSPRNG nonce source, IdP-subject/tenant-local subject separation, session ID compatibility and TTL cap. Migration 0021 is only an active-membership index/test; a least-privileged production pre-tenant resolver is still missing. |
| [#438 consent authority](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/438) | `322fa0b3254765ce435b965e89f6f7e695a41eb0` | Security watch passed; control-plane HTTP tests/dependency audit, Enterprise CI/PostgreSQL 16/17, CodeQL, SBOM and RustSec were running. | Draft; accepts verified session tokens and requires a production revocable verifier plus commit-time nonce-revocation/expiry recheck. External anchor provider and PostgreSQL checkpoint store remain absent. |
| [#439 operational evidence](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/439) | `f306071f704d8beb21d6d67b54a2bee86bf50bf4` | Enterprise CI/PostgreSQL 16/17, CodeQL, SBOM, RustSec and security watch all passed. | Ready for review; no merge. A trusted artifact-verifier callback is mandatory; metadata-only manifests cannot establish readiness. |
| [#441 operator audit SQL](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/441) | `9fdff2cf32ba327d094788fdcde2d4f70f713e6b` | Security watch passed; Enterprise CI, CodeQL, SBOM and RustSec were running. | Draft, intentionally stacked on #437 (migration 0021 precedes 0022). Adds a SECURITY INVOKER, tenant-context-bound, idempotent operator-overview audit append function and PostgreSQL regression; the Rust database-driver implementation of OperatorAuditSink remains outstanding. |

**Still not production complete:** customer OIDC/JWKS implementation and mapping; least-privileged persistent membership repository; concrete Rust PostgreSQL transaction/repository and audit-sink adapters; customer KMS/HSM/TPM custody and lifecycle; production external monotonic consent anchor and local checkpoint store; HTTPS listener/composition root, readiness/health, monitoring and incident response; backup/restore and rollback drills; independent security review and customer-lab evidence.

No physical device, customer IdP, production KMS/HSM, external anchor, live PostgreSQL deployment, backup/restore or fleet test is claimed. Remote execution, lease dispatch, consent-dependent authority and Collective Defence remain disabled. All changes are engineering slices, not a release-readiness declaration.


### 20.11 — Canonical register and control-plane batch reconciliation — 5 December 2026, 09:35 IST

This entry supersedes earlier in-progress snapshots in sections 20.7 and 20.10 wherever newer exact-head evidence is available. It is based on live GitHub PR metadata, exact-head workflow runs, issue records and the register branch.

#### Canonical register state

- Public PR [#568](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/568) is closed without merge because it was based on stale Public main 36936976fcc5f3f577247d9c52bb7c9f69d7dfd2.
- Its documentation was ported onto fresh-main successor [#583](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/583), branch docs/register-fresh-main-december-5-20261205, based on 285b9b751615312f9771e20973de10b37bf97765, head da643eb271fe169216f5afdfba1bc42c49a34f5e. Its single changed file is docs/ENGINEERING-AUDIT-REGISTER.md.
- PR #583 exact-head UJANI CI, CodeQL, SBOM, installer-size audit and security-sensitive change watch all completed successfully (runs 47471485512, 47471485518, 47471485514, 47471485579, 47471485511). Unsigned preview installers were skipped by design. PR #583 remains open and unmerged pending review.
- Enterprise PR [#418](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/418) is merged and its docs/ENGINEERING-AUDIT-REGISTER.md pointer links to the canonical Public main document. Because #583 is not merged yet, Public main does not yet contain this addendum. Do not treat the Enterprise pointer merge as proof that the latest register content is on Public main.

#### Public implementation and exact-head evidence

| PR / issue | Latest disposition | Exact-head evidence / remaining gap |
|---|---|---|
| [Public #580](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/580) | Open, non-draft, unmerged; head 0b7e6c4805238990728270faec245789f186dc9c. | UJANI CI, CodeQL, SBOM, installer-size audit, Android compatibility, IPC policy manifest parity and security watch passed (runs 47358241380, 47358241287, 47358241890, 47358241313, 47358241345, 47358241868, 47458710757). Unsigned preview installer skipped. This gates the document workflow before its local side effects; it does not authorize every Tauri command or close #120. |
| [Public #582](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/582) | Open, non-draft, unmerged; head 7b124485ad9b087650d2371fbd00dca50202be58. | UJANI CI, CodeQL, SBOM, installer-size, Android compatibility, filesystem handle-race tests, IPC manifest parity and security watch passed (runs 47457561754, 47457561735, 47457561832, 47457561699, 47457561944, 47457561666, 47457561672, 47457617786). Unsigned preview installer skipped. Adds bounded document/PDF progress events; no installed-device cancellation/freeze verification is claimed. |
| [Public #120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) | Open; P1 remains incomplete. | The document workflow gate in #580 is one vertical slice only. Source review of current main confirms the shared guard_ipc_invoke validates the trusted window/origin, requires an explicit command policy classification, and gates peer-preview commands to the feature-enabled debug build; it then dispatches to the registered handler. The policy labels ReadOnly, ScopedLocalRead, LocalMutation, NativeConsent and ExternalTransfer are classifications, not by themselves per-command authorization or consent enforcement. The complete command-by-command capability/scope/consent/receipt matrix, including alternate invocation surfaces and behavioral denial-before-side-effect tests for every sensitive native command, remains outstanding. Each handler must enforce its own capability, path scope, consent and receipt semantics before side effects. Static command inventories and manifest parity are supplementary, not runtime authorization proof. |
| [Public #70](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/70) | Open; reliability/release gate remains unverified. | PDF progress events improve observability but do not prove the reported freeze is fixed. Need a reproducible trace with build SHA, OS build, action sequence and sanitized logs, plus installed-package PDF/cancel/navigation/recovery tests. Windows/macOS PDF worker isolation remains unavailable or unverified; Android PDF worker is unavailable. No physical-device pass claimed. |

Public #580 and #582 both modify apps/desktop/src-tauri/src/lib.rs; review/merge sequencing must reconcile the shared file and rerun the combined target branch. Do not merge based solely on each branch's independent green checks.

#### Enterprise identity, consent, audit and operator work

| PR | Exact head / branch relationship | Exact-head checks and actual scope | Still not delivered |
|---|---|---|---|
| [Enterprise #435](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/435) | 46c3a1e5fbcb0e82207e2fccd468c1a9f6344719, based on main | Enterprise CI, PostgreSQL 16/17, HTTP adapter format/tests/Clippy/dependency audit, CodeQL, SBOM, RustSec and security watch passed. Adds opt-in bounded read-only model/task-match HTTP route. | No production identity provider, live inventory repository, TLS deployment, lease, reservation or dispatch authority. |
| [Enterprise #436](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/436) | 0b1536c178bb98ad25d48b47d90fc3620b1bab7b, stacked on #435 | Enterprise CI, CodeQL, SBOM, RustSec and security watch passed. Adds read-only operator-console workflow with response identity/freshness/evidence checks. | Must reconcile/merge #435 first; no live production console/service deployment. |
| [Enterprise #437](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/437) | 57ff160c438743b3114d9edd165e42d711b30676, based on main | Enterprise CI, PostgreSQL 16/17, HTTP adapter tests, device-authority lease-revocation regression, CodeQL, SBOM, RustSec and security watch passed. Adds verified IdP-subject/membership/session contracts and protected session-key provider bridge. | No customer OIDC/JWKS verifier, authoritative production membership repository, customer KMS/HSM integration or deployed identity service. PR remains open and unmerged. |
| [Enterprise #438](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/438) | c3dbe27871a4c6d4f614514feaaed60db417c66e, based on main | Enterprise CI, PostgreSQL 16/17, HTTP adapter tests, CodeQL, SBOM, RustSec and security watch passed. Adds administrator-only pending-consent checkpoint coordinator, receipt verification, fail-closed authority activation and idempotent retry. | Draft; no independent production monotonic anchor provider, durable PostgreSQL pending/anchored checkpoint store, production receipt trust root/key rotation or restore/rollback drill. |
| [Enterprise #439](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/439) | f306071f704d8beb21d6d67b54a2bee86bf50bf4, based on main | Enterprise CI/PostgreSQL 16/17, CodeQL, SBOM, RustSec and security watch passed. Adds fresh, structured fail-closed customer evidence manifest. | Metadata/structure validation is not cryptographic artifact authentication or customer sign-off; production controls must independently supply evidence. |
| [Enterprise #440](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/440) | e22367b45be320a83298c9b3792777a4e5d5e829, based on main | Enterprise CI, CodeQL, SBOM, RustSec and security watch passed. Expands identity/key custody/audit/rollback/consent evidence gates. | Checklist and tests do not create the underlying OIDC, key custody, audit or anchor providers. |
| [Enterprise #441](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/441) | 3bdc8ef406cfe5d927dff92f235d92cb22e8bbdc, stacked on #437 | Enterprise CI including PostgreSQL 16/17, CodeQL, SBOM, RustSec and security watch passed (run set 47473840039, 47473840072, 47473840047, 47473840066, 47473840052). Corrections removed ambiguous SQL output naming, fixed persisted chain-link assertion and aligned append-only checks with runtime's least-privileged table grants. | Draft and unmerged; #437 must be reviewed/merged/reconciled first. This is the SQL append boundary, not yet the Rust PostgreSQL-backed OperatorAuditSink composition or production audit service. |

All seven Enterprise PRs above remain unmerged. Exact-head hosted CI success is not a production deployment, customer integration, independent human security review or customer acceptance. #436 and #441 have explicit stacked-base dependencies.

#### Open issue status and blockers not yet implemented

- [Enterprise #353](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/353) remains open. Database role hardening and transaction-local tenant isolation tests exist, and #437 adds verified-principal/session contracts. Still required: customer-selected OIDC/JWKS verification, authoritative persistent membership lookup, service-owned PostgreSQL pool/transaction adapter deriving tenant and role only from the verified principal, cancellation-safe rollback/connection cleanup, and adversarial real-provider integration tests.
- [Enterprise #356](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/356) remains open. #438 adds coordinator logic; the earlier #431 contract is not a provider. Still required: a separately administered monotonic trust service with atomic compare-and-append and independently verifiable receipts, durable pending/anchored checkpoint persistence, key rotation/revocation, replay/fork/rollback rejection, outage/retry and backup/restore recovery drills. A local HMAC chain, same-host database, KMS/HSM alone, or ADR cannot substitute for the independent monotonic anchor.
- [Enterprise #414](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/414) and [Public #542](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/542) remain open for coordinated OS keyring/Secret Service and RustSec/yanked dependency remediation. Enterprise #399 remains a stale draft AES-GCM migration candidate and is not a verified current-main migration. Do not hand-edit Cargo.lock, suppress advisories or claim the keyring adapter is KMS/HSM custody.
- The production Rust database adapter/audit-sink composition, real HTTPS service composition root, customer configuration/secrets lifecycle, health/readiness/monitoring, backup/restore, incident response, independent penetration review and customer-lab sign-off remain unimplemented or unverified.
- Dual organisational + individual consent must be enforced through the full lifecycle, including withdrawal racing with lease/session operations and durable revocation. The current coordinator slice is not proof of the complete lifecycle.
- Remote worker execution, lease dispatch, Collective Defence mutation and production consent-dependent authority remain disabled.

#### Required next engineering order

1. Review and reconcile Public #580/#582 shared lib.rs changes; merge only after combined exact-head checks and review.
2. Complete Public #120 as a handler-by-handler authorization and denial-before-side-effect matrix. Add behavioral tests for all sensitive command families, including model download/update, filesystem import/export, history/settings persistence and cloud/network operations.
3. Keep Public #70 open; strengthen reproducible diagnostics and automated VM/package tests where possible, but preserve NOT RUN for physical-device checks.
4. Review Enterprise #437 identity boundary; then rebase/reconcile stacked #441, implement the Rust DB-driver audit-sink transaction and commit-before-success semantics.
5. Review #435 before #436; validate the operator path against a real customer-hosted composition, not only test service ports.
6. Extend #438 with the durable pending/anchored PostgreSQL state machine and implement a customer-administered independent anchor adapter only after the trust domain/provider is selected.
7. Keep #439/#440 as hard evidence gates; populate only with independently verifiable, fresh customer evidence.
8. Resolve #414/#542/#399 through coordinated current-main dependency migrations, generated lockfiles and platform credential-store tests.

#### Release/evidence status

- Public: exact-head checks for #580, #582 and register #583 passed as listed; unsigned preview installer jobs were skipped. Public #120 and #70 remain open. No installed-device PDF/freeze/recovery pass, complete IPC authorization pass, signing approval or release readiness is claimed.
- Enterprise: exact-head checks for #435–#441 passed as listed, with #441 still draft and stacked on #437. #353/#356 remain open. No live customer OIDC/JWKS, production PostgreSQL service deployment, KMS/HSM, independent monotonic anchor, backup/restore drill, fleet/agent execution or customer-lab sign-off is claimed.
- Register discipline: update this register after every meaningful code change, PR closure/merge/rebase, exact-head CI result, regression, dependency finding, decision or blocked external integration. Every entry must distinguish code present, automated checks, platform verification, human verification, integration verification and release readiness. A merged PR is not equivalent to a completed product capability.


## 20.20 — Public IPC bounds merged; Enterprise audit append validated; duplicate branches reconciled — 5 December 2026

### Public AI
- PR #587 merged to `main` as `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- Exact-head UJANI CI, CodeQL, SBOM, Android native compatibility, IPC policy manifest parity, security-sensitive change watch and installer-size audit passed. The installer-size run completed for Ubuntu, macOS and Windows. Unsigned preview installers were skipped by design.
- Scope remains deliberately narrow: reject invalid/oversized text and image payloads before blocking-pool dispatch/parser entry. Tauri has already deserialized IPC values before handler entry, so this does not prevent initial IPC allocation and does not complete #120 authorization.
- #120 remains open for command-by-command capability, scope, consent, receipt and denial-before-side-effect enforcement. #70 remains open for installed-package PDF cancellation/freeze/recovery evidence.

### Enterprise AI
- PR #447 latest head `d85c1a729e49fd720d96f4db6526bae382e48271` passed the refreshed PostgreSQL 16 and 17 tenant-isolation jobs, Linux/macOS/Windows policy tests, HTTP adapter tests, dependency audit, SBOM, CodeQL, RustSec and security-sensitive change watch.
- Manual source review confirmed the SQL append function is SECURITY INVOKER, checks transaction-local tenant identity, fixes the event type, restricts role/outcome values, enforces a ±30,000 ms timestamp window, uses stable UUID idempotency, and narrows runtime table/sequence grants. The PostgreSQL regression exercises the function as `ujani_runtime`.
- PR #447 remains draft pending independent review of SQL/RLS/idempotency and least-privilege semantics. Do not describe the SQL migration as a production Rust audit sink: the Rust PostgreSQL-backed `OperatorAuditSink`, service transaction composition and independent monotonic anchor are still missing.
- PRs #441 and #442 were closed as superseded after confirming migration 0021 is present on Enterprise main and #447 is the clean-main successor for migration 0022. Their branches were not deleted.

### Duplicate register reconciliation
- Public PR #584 was closed as superseded. This fresh-main register successor is based on Public main after #587.
- PR #586 is now stale-base because #587 merged after it was created. Do not merge #586; this section and the new branch supersede it. Preserve its branch for traceability.

### Current implementation blockers (unchanged)
- Public #120: full runtime authorization matrix and negative behavioral tests.
- Public #70: PDF worker resource/cancellation/freeze recovery and installed-device validation.
- Enterprise #353/#90: production customer OIDC/JWKS verifier, persistent membership repository and tenant-derived PostgreSQL transaction composition.
- Enterprise #356: separately administered monotonic compare-and-append anchor, verifiable receipts and durable checkpoint/recovery store.
- Enterprise audit: production Rust database adapter/sink and transaction commit-before-success.
- Dependency remediation: Public #542 and Enterprise #414/#399 coordinated lockfile, RustSec and OS credential-store validation.
- Human/device/customer-lab tests remain NOT RUN where no hardware/provider is available. Hosted CI does not establish installed-device or production deployment readiness.


## 20.21 — Next Public IPC and Enterprise identity integration slices — 5 December 2026

### Public #120
- PR #589, head `ff624e51c5866d2dd0fc83906edcf6f2f2778cd7`, changes the peer-preview `list_trusted_peers` command to use the existing security database read-only opener. A fresh install now returns an empty list without creating app-data storage or initializing SQLite. A regression covers empty/missing-store behavior.
- This is a narrow command-side-effect correction. Peer-preview remains excluded from the default build and gated behind the explicit debug feature. No peer transport or remote execution is enabled.
- #120 remains open: complete command-to-capability/scope/consent/cancellation/resource-limit/receipt matrix, plus behavioral negative tests across every sensitive command family.

### Enterprise #353
- PR #448, head `5fe80750f319c314273d4f85f801acf81e0cd807`, changes `OperatorMembershipRepository` to an asynchronous, cancellation-aware future and makes operator-session issuance await the authoritative membership lookup. This removes the synchronous-repository mismatch for future async PostgreSQL adapters.
- Existing tests continue to require tenant and role to come from the authoritative membership result and reject unavailable, ambiguous, missing or mismatched membership. This is an adapter-contract improvement only.
- No concrete PostgreSQL pool/repository, OIDC/JWKS verifier, HTTP listener, customer configuration or service transaction composition is added. #353 remains open.

### Enterprise audit append
- PR #447 has been marked ready for review after all exact-head automated checks passed. No independent review submission is yet recorded. It remains unmerged until SQL/RLS/idempotency and least-privilege review is completed. The production Rust audit sink and external monotonic anchor remain separate blockers.


## 20.22 — Public PDF capability truthfulness correction opened — 5 December 2026

### Public #70
- PR #590, head `f3534c3fa22530c4b5765d5b2eeae14631624a73`, changes the capability snapshot to report PDF extraction as Unavailable on Windows and macOS, matching the documented fail-closed platform policy. Android remains Unavailable; Linux remains Unknown pending device-level isolation probes.
- This does not enable extraction or change worker execution. Exact-head Rust/native CI and security checks are pending.

### Public #120
- PR #589 exact-head CI jobs passed on `ff624e51c5866d2dd0fc83906edcf6f2f2778cd7`: Rust dependency audit, frontend dependency audit, TypeScript build, Rust core tests, Rust lint, GitHub Actions lint and Tauri native tests on Ubuntu, macOS and Windows. No merge is claimed; the PR remains draft pending review/merge gates.

### Enterprise #353/#356
- PR #448 exact-head head is `e889174791063ff6a9e811c33345a99abeb1682e` (corrected from the stale SHA previously recorded in this register). It passed Enterprise CI, PostgreSQL 16/17, customer-hosted HTTP adapter, CodeQL, SBOM, RustSec and security-watch checks. No independent review is recorded; keep unmerged pending review.
- The #356 coordinator tests already model commit-time expiry and revocation rejection after the external anchor operation. They remain fake-store tests. There is still no production PostgreSQL `PendingConsentCheckpointStore`, external monotonic anchor provider, provider key lifecycle, or customer restore/recovery drill. Do not add a duplicate in-memory implementation or claim #356 complete.


### Enterprise #353 follow-up — async identity expiry race
- The current #448 head is now `121c47e926de330ad14abd3e836abb269c238554`. A review pass found that the original async membership change still used the pre-I/O timestamp when minting a session; an assertion could expire while the membership future was pending.
- Added an injected `IdentityClock`, a post-membership time sample, expiry/skew revalidation, and a regression that advances trusted time during the asynchronous lookup. The production host can inject `SystemIdentityClock`; tests use deterministic clocks.
- New exact-head Enterprise CI, PostgreSQL 16/17, HTTP adapter, CodeQL, SBOM, RustSec and security-watch workflows are pending. PR #448 is draft and remains unmerged. The production OIDC/JWKS verifier and PostgreSQL membership repository remain unimplemented.

- Follow-up CI note: the first run on the post-lookup expiry regression failed only the control-plane `cargo fmt --check` step. Formatting was corrected in commit `5fe80750f319c314273d4f85f801acf81e0cd807`; all exact-head Enterprise workflows have been restarted and are pending. No functional test failure has been reported on the corrected head yet.


## 20.23 — Additional parallel regression guards — 5 December 2026

### Public #70 — bounded decoder cancellation/deadline release guard
- PR #590 head is now `bf1afb4f6fa3a8d4031489bf4be593275132c7bc`.
- Added `missing_pdf_decode_cancellation_guards` to `scripts/check_native_command_security_map.py` and a regression in `scripts/test_native_command_security_map.py`. CI now checks that `process_selected_pdf` awaits the off-thread base64 decoder through `await_task_with_limits`, with the active task token and 30-second decode deadline, rather than directly awaiting a detached blocking worker.
- This protects the already-implemented cancellation/deadline wrapper against future regression; it does not prove that a blocking decode can be forcibly interrupted. Its permit remains held until the blocking worker actually exits.
- The prior exact-head PR #590 run on `938c0567...` passed native Linux/macOS/Windows, Android ARM64 compile, Rust core/lint/dependency audit, TS build, CodeQL, SBOM, and all three installer-size jobs. New exact-head checks for the added static guard are pending.

### Enterprise #353 — clock-source failure regression
- PR #448 head is now `121c47e926de330ad14abd3e836abb269c238554`.
- Added a test where the injected identity clock succeeds before membership lookup but becomes unavailable at the required post-lookup revalidation. Session issuance must return `ClockUnavailable`; it must not fall back to the earlier timestamp or mint a session.
- Exact-head Enterprise CI, HTTP adapter, CodeQL, RustSec and SBOM checks all passed on `121c47e926de330ad14abd3e836abb269c238554`; PostgreSQL 16/17 and Linux/macOS/Windows policy tests also passed. No independent review is recorded; PR #448 remains draft and unmerged.

- Checker follow-up: the first new Public #590 CI run caught a false-positive in the static guard because the command legitimately uses `&token` earlier for capability discovery. The guard was corrected to check for `&token` inside the decoder timeout wrapper, and its test fixture now includes the earlier capability-probe use. Latest PR #590 head: `c33a260ddd837d3c3f1982399e1e4df22fe7f3f0`; exact-head CI restarted. This was a test-guard defect, not a product-code failure.

- Follow-up CI found the guard's negative-test expected diagnostic was too broad: when the wrapper was deliberately removed, the helper correctly reported the missing wrapper before checking token order. The diagnostic and test expectation are now separated and corrected. Latest PR #590 head: `f3534c3fa22530c4b5765d5b2eeae14631624a73`; exact-head workflows have been restarted. The prior head's static manifest check passed; the remaining test failure was confined to this newly added regression's expected error string.


## 20.24 — Parallel security hardening and cross-repository regression audit — 5 December 2026

### Enterprise #353 — runtime-role delegation hardening
- Current Enterprise main at review start: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- Source review found migration 0020 verified exclusive membership for `ujani_service -> ujani_runtime` but did not explicitly reject an existing PostgreSQL membership `ADMIN OPTION`. That option can allow the service login to delegate runtime-role membership.
- Opened draft PR [Enterprise #449](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/449), exact head `34c345ccbe1963270ff0b930fad242680d012565`. It adds forward-only migration 0022, extends the existing `test_runtime_role_login_boundary.sql` (no duplicate test harness), and extends the existing PostgreSQL 16/17 CI chain. CI deliberately seeds a legacy `ADMIN OPTION` after migration 0021, applies migration 0022, and reruns the existing boundary regression.
- Exact-head security-sensitive change watch passed. Enterprise CI (including PostgreSQL 16/17), CodeQL, SBOM, RustSec and device-authority workflow were still pending/in progress at register update. No local PostgreSQL/docker runtime was available in the engineering environment; hosted database integration tests are the validation gate. PR remains draft and unmerged pending exact-head checks and independent SQL review.
- This is a refinement of existing migrations 0020/0021 and issue #353, not a replacement role boundary. No production OIDC/JWKS, membership repository or service transaction composition is implied.

### Public #120 / #70 — current-main and active-PR audit
- Public main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`. Observed exact-main UJANI CI, CodeQL, parser-fuzz smoke, SBOM and native IPC policy-manifest parity workflows passed.
- PR #589 remains draft at `ff624e51c5866d2dd0fc83906edcf6f2f2778cd7`; its read-only peer-preview store change is already separately tracked. PR #590 remains draft at `f3534c3fa22530c4b5765d5b2eeae14631624a73`; exact-head UJANI CI, CodeQL, SBOM, Android compatibility, IPC manifest parity, installer-size and security-watch checks passed; unsigned preview installer jobs were skipped by design.
- Re-read #120 and #70. Public #580/#587 are already merged on main; #589/#590 are active, non-overlapping slices. The complete per-command capability/scope/consent/receipt and denial-before-side-effect matrix remains open under #120. Installed-package PDF isolation, freeze/recovery and physical-device evidence remain open under #70.
- No duplicate Public code branch was opened in this run: the current high-priority handler/PDF files and regression guards are already owned by active PRs, while the remaining device-dependent checks cannot be honestly completed in hosted CI. This is an audit/reconciliation result, not a claim that Public #120 or #70 is complete.

### Cross-repository execution discipline
- Public and Enterprise remain independently buildable; no shared protocol/API change was made.
- No PR was merged, no branch deleted, and no branch-protection or review gate bypassed.
- Continue from Enterprise #449 only after exact-head PostgreSQL 16/17 and cross-platform policy checks finish; continue Public #120 with the next unowned handler only after reconciling the active IPC branches and their source-file ownership.


## 20.25 — Fresh independent maturity re-score and migration-sequence integration hold — 5 December 2026

### Comparison baseline and scoring method
- The closest prior detailed static review is 4 December 2026: Public engineering maturity 6.4/10 and release readiness 3.5/10; Enterprise engineering maturity 6.1/10 and release readiness 2.8/10. A separate 4 Dec conversation repeated 7.0/6.3 as earlier audit scores, explicitly not a fresh re-score; those higher values are not used as today's baseline.
- Today's scores are repository/source/architecture assessments. They are not performance benchmarks, installed-device test scores, customer-lab evidence or release approvals. Hosted CI is counted only as automated evidence for the exact tested commit.
- Public current main: `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`. Enterprise current main: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.

### 5 Dec self-audit scores
| Dimension | Public | Enterprise |
|---|---:|---:|
| Architecture | 7.5/10 | 7.5/10 |
| Core implementation | 7.1/10 | 7.1/10 |
| Security foundations | 6.1/10 | 6.6/10 |
| Integration completeness | 5.5/10 | 4.6/10 |
| Performance engineering | 6.1/10 | 6.0/10 |
| Maintainability | 6.5/10 | 6.5/10 |
| Production readiness | 3.5/10 | 2.8/10 |
| **Overall engineering maturity (self-assessed)** | **6.5/10** | **6.2/10** |
| **Release readiness (separate score)** | **3.5/10** | **2.8/10** |

- Public's small maturity improvement reflects the merged #587 native IPC preflight bounds and current exact-main automated checks. It does not close the full #120 authorization/receipt matrix. PR #590's PDF capability/cancellation changes and PR #589's read-only peer listing remain unmerged and are not counted as delivered main-branch functionality.
- Enterprise's small maturity improvement reflects the main-branch fail-closed consent checkpoint coordinator and its policy/test coverage. It remains a provider-neutral coordinator with fake test stores, not a production PostgreSQL checkpoint store, real independently administered anchor, production OIDC/JWKS verifier, or deployed service composition. PR #448's async membership adapter contract and PR #447's SQL audit append are not merged and are not counted as production integration.
- No score increase is assigned to release readiness: neither app has the required installed-device/customer environment validation or complete production integration.

### Exact-head CI recheck
- Enterprise PR #449 head `34c345ccbe1963270ff0b930fad242680d012565`: PostgreSQL 16 and 17, Ubuntu/macOS/Windows policy tests, CodeQL, SBOM, RustSec, security-sensitive change watch and device-authority lease regression all completed successfully. It remains draft and unmerged.
- Public register PR #588 head `b6cd8314b8ce75b697e1264a37809b2cd124ca3e`: UJANI CI, CodeQL, SBOM, installer-size audit and security-sensitive change watch passed; unsigned preview installers were skipped by design. PR #588 remains draft/unmerged.
- Public PR #590 head `f3534c3fa22530c4b5765d5b2eeae14631624a73`: UJANI CI, CodeQL, SBOM, Android compatibility, IPC manifest parity, installer-size audit and security watch passed; unsigned preview installers were skipped. This does not prove actual PDF isolation or freeze/recovery on installed devices.

### Migration sequence collision — release-blocking integration defect
- Enterprise PR #447 adds `migrations/0022_operator_overview_audit_append.sql`.
- Enterprise PR #449 adds `migrations/0022_runtime_role_no_admin_option.sql`.
- Both are based on Enterprise main `f008dbb45f2d0138cc64872cb883aac32b58fa71`; both claim migration number 0022. They cannot be merged as-is into one ordered migration chain.
- Posted the finding on both PR conversations (#447 and #449). Both must remain unmerged until migration numbering/order and the combined PostgreSQL 16/17 migration sequence are reconciled and revalidated. Passing isolated PR #449 CI does not prove the combined chain.
- Do not close either PR or silently renumber a migration without updating its dependent workflow, test comments and register. No merge or branch deletion was performed.

### Remaining release blockers (unchanged)
- Public: complete native IPC command-by-command authorization, capability/scope/consent/receipt and denial-before-side-effect matrix; installed-package PDF isolation/freeze/recovery; dependency remediation; signed release pipeline and supported-device validation.
- Enterprise: production OIDC/JWKS identity verification, concrete tenant membership repository and transaction composition, production Rust audit sink with commit-before-success, durable PostgreSQL checkpoint store, separately administered monotonic anchor and key custody, customer-hosted deployment/backup/restore verification.
- Remote worker execution and collective defence remain disabled pending their separate trust, consent, isolation, lease, replay and result-verification gates.
- Human/device/customer-lab validation remains NOT RUN. Do not present these scores as release certification.


- Register follow-up after the score/collision entry: PR #588 head advanced to `380644b720c8a1a62e1cb56ccd6aadec8fa410f3` to record this audit. Its new exact-head GitHub Actions checks were queued at the time of this note; the previously listed green results apply to prior head `b6cd8314b8ce75b697e1264a37809b2cd124ca3e`, not the new head. Recheck the new SHA before treating the register update as validated.


## 20.26 — Corrected Enterprise migration order after PR #449 renumbering — 5 December 2026

- Integration review confirmed the collision recorded in §20.25: Enterprise PR #447 owns migration 0022 (`0022_operator_overview_audit_append.sql`).
- Corrected Enterprise PR #449 on branch `fix/runtime-role-admin-option-boundary-20261205`: renamed its migration to `0023_runtime_role_no_admin_option.sql`, updated the PostgreSQL CI reference, and removed the colliding 0022 file. The corrected PR head is `d6a6e09002381395ced1df99b4f3bdf7c738180d`.
- PR #449 is explicitly dependent on #447. Required order: independently review and merge #447 first; then validate the combined 0022→0023 PostgreSQL 16/17 chain on the resulting main history before considering #449. Both remain unmerged; no merge was attempted.
- Exact-head CI/CodeQL/SBOM/RustSec/security-watch checks for corrected #449 head `d6a6e09002381395ced1df99b4f3bdf7c738180d` were queued/in progress at this update. Previous green checks on old head `34c345ccbe1963270ff0b930fad242680d012565` are stale for the corrected PR.
- Public main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`; Enterprise main remains `f008dbb45f2d0138cc64872cb883aac32b58fa71`. No cross-product runtime dependency or remote execution was introduced.


## 20.27 — Cross-repository schema and model-inventory compatibility verification — 5 December 2026

- Compared the default-branch Git blob identities, not merely filenames, for the shared task-contract v1 schema (`566a0d72babd58636a3ef40e55b5c44168776522`), model/runtime inventory v2 schema (`6f1d5a6dd3b70a4b5e78203a20a67b71ed35a489`) and shared-contract manifest (`3115010d11953e6b8de4a454139070e475551da5`). Each blob is identical in Public main `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c` and Enterprise main `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- The RFCs explicitly retain legacy Public peer protocol v2 and Enterprise WorkloadManifest v1 as non-wire-compatible. The shared task contract is a separate optional v1 boundary; schema parity is not transport, authenticated identity, atomic dual-consent/replay/lease admission, dispatch, execution or receipt interoperability.
- Model/runtime inventory v2 remains metadata-only. Public reports personal-local observations and explicit owner model selection; Enterprise must accept only enrolled/authorised device metadata and expose privacy-minimised planning data. Unknown/stale/estimated facts cannot establish placement. No prompt, file or private content crosses this boundary.
- Documentation drift remains: Public's RFC still labels the common v1 section as a proposal, while Enterprise's RFC records the shared schemas and native decoder/verifier status more explicitly. Sync wording without changing the identical schema or implying a live runtime bridge.
- Exact-head validation for the register PR remains in progress on Public PR #588 head `4d365f444c0fe6ed8fc06e4ea3cdbbda24fd9c21`; this update does not claim those checks have passed.


## 20.28 — P0/P1 dispatch and identity boundary follow-up — 6 December 2026

### Public AI — native IPC dispatch denial regression
- Opened draft PR #591 at head `29c549a8c98da699db9d8cb0ba1881a028368e3f` from `fix/ipc-denial-before-dispatch-20261206`.
- The peer-preview policy is now evaluated through a lazy dispatch helper. A denied policy returns without invoking the handler; the denied invoke remains available for explicit rejection. Unit regressions cover denied handler non-invocation and exactly-once permitted dispatch.
- Exact-head checks completed successfully: UJANI CI, CodeQL, SBOM, Android native compatibility, installer-size audit, native IPC policy manifest parity and security-sensitive change watch. Unsigned preview installers were skipped by design.
- This is one narrow dispatch-gate regression, not completion of Public issue #120. Per-command authorization, trusted capability/scope enforcement, consent and receipt coverage, alternate invocation surfaces and installed-device validation remain open. PR #591 remains draft/unmerged pending review and broader audit.

### Enterprise AI — bounded async authoritative membership lookup
- Continued draft PR #448 at corrected head `6d81c39d8a59a364c985dda5b730a5ce327f3f84` on `feat/async-identity-membership-boundary-20261205`.
- The asynchronous authoritative membership lookup has a bounded five-second deadline and distinct fail-closed timeout outcome. The branch also revalidates assertion expiry after membership I/O and retains authoritative tenant/role resolution; a formatting defect reported by the customer-hosted adapter workflow was corrected.
- Exact-head checks completed successfully: Enterprise CI, customer-hosted control-plane HTTP adapter, CodeQL, SBOM, Rust dependency audit and security-sensitive change watch.
- This does not supply a production PostgreSQL membership repository, OIDC/JWKS verifier, deployed HTTP service, production credentials or key custody. Dropping a pending Rust future does not alone prove server-side query cancellation or pooled-connection cleanup; the eventual adapter must demonstrate both.

### Cross-repository controls and next P0/P1 sequence
- No shared runtime dependency was introduced. Public and Enterprise remain independently buildable and independently authorised.
- Enterprise #447 remains held for independent SQL/RLS/idempotency review; its earlier exact-head checks do not replace that review. Enterprise #449 remains dependent on #447 and requires exact-head revalidation of its corrected 0023 migration before the ordered 0022→0023 chain can be accepted.
- Next Public P0: continue the handler-by-handler IPC authorization/denial-before-side-effect matrix, starting with commands not already owned by #589–#591; preserve receipt and consent ordering.
- Next Enterprise P0/P1: specify and test the customer-hosted async membership repository transaction contract, including pre-tenant lookup privilege, cancellation/connection return, transaction-local tenant context, RLS under the non-owner runtime role and pooled-session reuse; then compose the tenant-bound Rust audit sink only after the migration and DB adapter boundaries are concrete.
- Production key custody, independently administered anti-rollback anchoring, device isolation, physical-device/customer-lab checks and remote execution remain external or blocked gates. Do not mark these complete based on mock tests or hosted CI.
- No PR was merged, no branch was deleted, and no remote execution capability was enabled in this batch.


## 20.21 — Receipt metadata privacy, exact-head compile regressions and anchor timeout evidence — 6 December 2026

### Public AI — PR #592
- PR #592 (`fix/folder-import-receipt-metadata-20261206`) removes filenames, paths and raw document/text/PDF content from selected-folder and document-processing receipt digest inputs. Receipt context is now limited to operation/model/mode, file count and byte-length/language metadata as appropriate. This prevents content-derived digest equality/linkability and low-entropy dictionary guessing; it intentionally does not preserve content-level deduplication.
- Added regression tests for folder receipt independence from private names and same-sized content, and document receipt dependence only on approved operational metadata.
- Exact-head build failures exposed a missing test-module import for `local_document_receipt_context`. Corrected in commit `5221b03569654f674b8193fc5415f3149cdf3f4b`.
- A subsequent existing source-wiring guard still required the old `local_receipt_context` marker in `execute_document_workflow`. Updated the guard to require `local_document_receipt_context` in both policy and ordered-marker checks. Current PR head: `8ff121fc918e770dbc9fcd76bc84354525d767cf`.
- At register update time, current-head UJANI CI, filesystem handle-race, CodeQL, SBOM and platform checks were queued/in progress; IPC policy parity and security-sensitive change watch had passed. No current-head Rust test or cross-platform pass is claimed yet. The preceding head's Rust compile failures are superseded by the import correction, but the latest run must prove it.
- PR #592 remains draft/unmerged. It does not complete Public issue #120 or establish receipt/SQLite crash atomicity or OS filesystem isolation.

### Enterprise AI — PR #450 and integration status
- PR #450 adds a five-second customer-operated consent-anchor provider deadline, maps timeout to fail-closed `AnchorError::Unavailable`, drops the timed-out future, and tests cancellation. A timeout remains an ambiguous remote outcome; retries must use the same tenant/idempotency key and identical checkpoint.
- Code-bearing head `27403039b2fb6b81ab2ae4cd4e880a6b9c1cb818` passed Enterprise CI, Rust dependency audit, CodeQL, customer-hosted HTTP adapter, SBOM and security watch. A subsequent documentation-only register update created current PR head `d34e35728799ca75276faa4df0bd5d18b3725acc`; its exact-head workflow rerun was still in progress at this register update.
- PR #450 remains draft/unmerged. This is caller-side timeout hardening, not a production monotonic anchor provider. Cancellation safety of each provider implementation remains an adapter obligation.
- PR #447's SQL append migration is a tested SQL call target, not a production Rust `OperatorAuditSink`. A Rust PostgreSQL adapter and a transaction boundary that commits the audit/consent/lease state before returning success remain absent.
- The shared task-contract v1, model/runtime inventory v2 and shared manifest are still byte-identical across both main branches: blobs `566a0d72babd58636a3ef40e55b5c44168776522`, `6f1d5a6dd3b70a4b5e78203a20a67b71ed35a489`, and `3115010d11953e6b8de4a454139070e475551da5`. This proves schema parity only, not live data exchange or authenticated end-to-end integration.

### Updated next-action order
1. Public: verify PR #592 exact-head Rust compile, receipt regressions, filesystem tests and all required CI; fix only failures reproduced from logs.
2. Public: continue command-by-command IPC authorization and denial-before-side-effect audit without duplicating PR #591.
3. Enterprise: implement/test the customer-hosted Rust PostgreSQL `OperatorAuditSink` and explicit commit-before-success transaction boundary, only after inspecting the current database pool/transaction architecture; otherwise document the missing customer driver/runtime as an external blocker.
4. Enterprise: preserve fail-closed anchor semantics until an independently administered provider and its deployment/key custody/recovery evidence exist.
5. Cross-repository: add end-to-end contract consumer tests only when authenticated, tenant-bound persistence and consent boundaries are present. Do not enable dispatch or prompt/content sharing.

### Evidence labels
- PR #592 receipt metadata changes: Implemented on branch; Unit-tested status pending exact-head CI; Integration/device verification not established.
- PR #450 timeout/cancellation: Implemented on branch; Unit-tested and CI-verified on code-bearing head `27403039b2fb6b81ab2ae4cd4e880a6b9c1cb818`; latest documentation-only head rerun pending; production-provider integration not established.
- Cross-repository schemas: byte-level parity verified on both main branches; runtime integration not verified.


## 20.29 — Daily comparison, capability inventory and delivery estimate — 6 December 2026

### Reconciliation of the latest exact-head evidence
- Public main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`; Enterprise main remains `f008dbb45f2d0138cc64872cb883aac32b58fa71`. No main-branch code was changed in this sequence.
- Public PR #592 current head is `8ff121fc918e770dbc9fcd76bc84354525d767cf`. All nine workflow runs have now completed successfully: UJANI CI (including native tests on Ubuntu, Windows and macOS), CodeQL, IPC policy manifest parity, SBOM, filesystem handle-race tests, security watch, installer-size audit and Android compatibility. Rust core tests, Rust lint, Rust and frontend dependency audits, TypeScript build and workflow lint also passed within UJANI CI. The unsigned preview installer job was skipped by design. PR #592 remains draft/unmerged; hosted CI is not installed-device verification or independent security review.
- Public register PR #588 current head before this reconciliation was `4f2cd15c65c70b704043b953bd5e8dfdc486af52`; its CI and installer-size workflows are still running, with the Windows native test job outstanding. CodeQL, SBOM and security watch passed. This register update will itself trigger new exact-head checks.
- Enterprise PR #450 current head `d34e35728799ca75276faa4df0bd5d18b3725acc` has six successful workflow categories. PR #448 head `6d81c39d8a59a364c985dda5b730a5ce327f3f84` has six successful workflow categories. PR #449 head `252435e627ea1dc8654d9fdda1539f82bf28e709` has six successful workflow categories. PR #447 head `d85c1a729e49fd720d96f4db6526bae382e48271` has eight successful workflow entries; independent SQL/RLS/idempotency review remains required. These PRs remain unmerged; green CI does not itself authorise merging.
- The earlier 20.21 note that PR #592 exact-head Rust/native tests were pending is historical and superseded by the evidence above. Windows native CI is still in progress; do not mark the PR fully validated until it completes.

### Comparable self-assessment — 5 December versus 6 December
Scores use the same subjective 10-point engineering-maturity rubric and include reviewed open-branch implementation evidence, but do not treat unmerged code as released product capability.

| Measure | 5 Dec | 6 Dec | Change |
|---|---:|---:|---:|
| Public engineering maturity | 6.5 | 6.6 | +0.1 |
| Enterprise engineering maturity | 6.2 | 6.3 | +0.1 |
| Public release readiness | 3.5 | 3.5 | No change |
| Enterprise production readiness | 2.8 | 2.8 | No change |

- The small maturity increases reflect concrete privacy minimisation and regression work in Public #592, bounded fail-closed anchor timeout/cancellation in Enterprise #450, and completion of exact-head CI for the latest Enterprise #448/#449 candidates. These are narrow hardening increments, not a broad product leap.
- Release/production readiness does not increase: the new work is unmerged, Public's latest Windows CI job is not yet complete, and real identity, persistence, key custody, independent anchor, OS isolation, installed-device and customer deployment evidence remain absent.
- These are engineering judgement scores, not independent certification or a statistical measurement. Testing evidence is described separately and does not inflate the maturity score.

### Counted capability inventory (feature-family level, not PR or issue count)
The 29 feature families in sections 3 and 4 have been classified consistently. A family marked implemented may still have a limited scope or a separate deployment gate.

| Status | Public | Enterprise | Total |
|---|---:|---:|---:|
| Implemented within the stated bounded scope | 6 | 2 | 8 |
| Partial / foundations only; work remains | 7 | 8 | 15 |
| In progress | 1 | 0 | 1 |
| Not implemented / blocked | 1 | 3 | 4 |
| Intentionally not a built-in feature | 1 | 0 | 1 |
| **Total feature families** | **16** | **13** | **29** |

- Therefore, 8 of 29 are implemented within their explicitly bounded scope; 20 still need work (15 partial, 1 in progress, 4 not implemented); and one Public family (bundled antivirus/firewall) is intentionally out of scope because UJANI should use OS/customer-selected protection and warn rather than duplicate it.
- This is not a claim that only 20 engineering tasks remain. Each partial family contains multiple acceptance criteria; the issue/PR register also contains individual regressions, dependency fixes, platform tests and external integrations. Historical closed PRs, proposals and superseded PRs are not counted as new capabilities.
- Public implemented-family count includes the desktop shell, loopback Ollama inference adapter, bounded local file/folder search, bounded duplicate/large/recent previews, curated external handoff links, and updater trust guard. Public partial families include model selection, execution modes, PDF, writing-only email, reminders, encrypted history caveats and Security Watch. IPC authorization is in progress; OCR is not implemented.
- Enterprise implemented-family count means policy/persistence foundations for signed device lifecycle and bounded telemetry/admission, not a deployed fleet service. Eight other families remain partial foundations; independent rollback anchoring, OS workload isolation and remote execution are not implemented/blocked.

### Approximate delivery forecast — engineering estimates, not commitments
Assuming focused parallel work on both repositories, no new critical vulnerability, and timely CI:
1. **Next 3–5 engineering days:** finish the current Public #592 and register checks; continue the highest-risk IPC command matrix and receipt audit; close reproducible static/native regressions; complete safe dependency remediations that have verified upstream fixes.
2. **Following 5–8 engineering days:** implement the remaining code-owned P0 slices for Public PDF resource/cancellation and model/runtime selection boundaries; implement the Enterprise async PostgreSQL repository/audit transaction boundary and adversarial tests where the existing schema supports it; reconcile the shared-contract consumer tests.
3. **Following 5–10 working days, partly parallel:** complete integration hardening, recovery/concurrency tests, cross-platform CI and independent review. External OIDC/JWKS configuration, production key custody and the independently administered monotonic anchor require customer/provider decisions and cannot be honestly time-boxed by code changes alone.
4. **Release-candidate estimate:** approximately 3–5 calendar weeks for a candidate-level engineering package if external dependencies and CI access are available. This is not a promise of production release. Customer-hosted Enterprise production readiness may take 4–8+ weeks or longer because provider provisioning, OS isolation, customer deployment, recovery drills and independent human/device validation are not under repository-only control.

No schedule assumes unattended work between sessions. A completed code change, green hosted CI, independent review, integration verification and physical-device/customer validation remain separate gates.

### Updated priority order
1. Complete current Public #592 exact-head Windows CI and review receipt helper call sites for any remaining content-derived digest inputs.
2. Continue Public #120 handler-by-handler capability/scope/consent/receipt matrix and denial-before-side-effect tests, excluding commands already owned by #589–#591.
3. Resolve Public #73/#542 dependency findings with evidence-backed version changes; do not suppress advisories or hand-edit lockfiles.
4. Complete Public #70 PDF limits/cancellation and platform isolation/recovery gates; do not claim Windows/macOS/Android extraction isolation where unsupported.
5. Enterprise: independent review of #447 SQL/RLS/idempotency and #449 migration chain; then implement the concrete async PostgreSQL membership/audit/transaction adapter and pool-safe tenant context.
6. Enterprise: retain fail-closed anchor semantics until an independent provider, production identity, protected keys and restore/rollback evidence are available.
7. Cross-project: keep schemas identical but do not enable task dispatch, prompt sharing or a runtime dependency between Public and Enterprise until tenant-bound identity, consent, persistence and receipts pass end-to-end tests.


## 20.30 — Live evidence follow-up — 6 December 2026, 20:10 IST

### Exact-head workflow reconciliation
- Public PR #592 remains draft/unmerged at `8ff121fc918e770dbc9fcd76bc84354525d767cf`. A fresh GitHub Actions lookup returned six workflow runs, all completed successfully: UJANI CI, CodeQL, Public SBOM, installer-size audit and security-sensitive change watch; the unsigned preview installer workflow was skipped by design. UJANI CI contains the native/platform and dependency/test jobs described in the PR. No physical-device test or independent security review is claimed.
- Public PR #588 register branch was at `15c84e6bffbe4fd017b15a5d01a3a55c807bf76b` at this check. Six workflow runs completed: CI, CodeQL, SBOM, installer-size audit and security watch succeeded; unsigned preview installers were skipped. This evidence applies only to that exact documentation commit. Any subsequent edit requires a new exact-head check.
- Public PR #591 remains draft/unmerged at `44a832bc3719ae1d044013a0c7f7fe7ec1dd51c4`. Seven workflow runs succeeded (CI, CodeQL, Android compatibility, installer-size, IPC manifest parity, SBOM and security watch); unsigned preview installers were skipped. The scope remains denial-before-handler for the peer-preview dispatch path, not the full command-by-command #120 authorization matrix.
- Enterprise PR #450 remains draft/unmerged at `d34e35728799ca75276faa4df0bd5d18b3725acc`; all six returned workflow runs succeeded (Enterprise CI, HTTP adapter, Rust dependency audit, CodeQL, SBOM and security watch). This proves the timeout/cancellation regression on that commit, not a live production anchor.
- Enterprise PR #448 at `6d81c39d8a59a364c985dda5b730a5ce327f3f84` has six successful workflow runs. PR #447 at `d85c1a729e49fd720d96f4db6526bae382e48271` has eight successful workflow entries, including a duplicated security-watch entry; independent SQL/RLS/idempotency review remains outstanding. PR #449's current description says exact-head checks are running after the migration was renumbered to 0023; the earlier head's green checks do not validate the updated branch. Its current exact head must be re-read before any merge decision.

### Public receipt source review
- Inspected `apps/desktop/src-tauri/src/lib.rs` at PR #592 head. Production document, selected-document, workflow, PDF and local-translation receipt paths now use the metadata-only document receipt helper; raw `local_receipt_context` calls remaining in that file are the model-download metadata path, the helper definition and unit-test fixtures. This source inspection complements the focused regressions and static guards; it is not proof of every receipt path elsewhere in the application.
- PR #592 deliberately avoids filename/path and source-content-derived digests. The receipt still identifies the operation/model and approved operational metadata (mode, content byte length, language/count fields), while task identity remains available to the ledger. Content-level deduplication is intentionally not provided.

### Enterprise PostgreSQL adapter architecture finding
- Inspected the current `apps/control-plane/Cargo.toml`, `apps/control-plane/src/lib.rs` and `crates/ujani-enterprise-policy/src/operator_control_plane.rs`. The customer-hosted HTTP crate is a router library with no listener/composition root and no PostgreSQL driver dependency. Its overview service port is synchronous; the policy repository's `load_tenant_overview` and audit sink's `append` are synchronous traits. The service currently performs a repository read followed by a separate audit append; it does not own a shared database transaction.
- Therefore, adding a SQLx implementation of `OperatorAuditSink` alone would be unsafe/incomplete: it could append durably but could not atomically bind the read/authority decision, tenant context and audit event to one transaction, and synchronous database work could block the HTTP runtime. No production DB pool, trusted composition root, or deployment configuration exists in this workspace.
- Safe next implementation boundary: introduce an async, transaction-scoped repository/service port with a verified-principal-derived tenant context; keep connection acquisition, tenant context setup, business reads/writes and audit append inside one transaction; commit before success response; rollback on error/cancellation; test pooled-connection tenant A/B alternation, rollback, cancellation and connection failure. Only then add a customer-configured PostgreSQL driver/pool adapter and deployment composition. Do not add a speculative DB driver or enable remote execution before this boundary is designed and tested.

### Current decision
- Keep #592, #588, #591, #447, #448, #449 and #450 unmerged pending their respective independent review and exact-head gates. Do not treat a green workflow as merge approval.
- The previous 29-family inventory remains the capability count; this section updates evidence and records a concrete Enterprise architecture blocker, not a new feature count.


## 20.31 — Enterprise async tenant transaction contract — 6 December 2026

- Draft Enterprise PR [#451](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/451), branch `feat/async-tenant-transaction-boundary-20261206`, current head `9109cfd74fefacd57f25b80687bac56df42b7aa2` (base Enterprise main `f008dbb45f2d0138cc64872cb883aac32b58fa71`).
- Adds a provider-neutral async transaction interface for tenant-scoped operator overview reads and audit writes. The factory receives a server-verified `VerifiedPrincipal`; the transaction's tenant must match before any query. The read and audit append share one transaction; success is returned only after commit. Repository failure is audited before its error is returned; audit failure, invalid tenant and commit failure fail closed.
- Adds fake-backed tests for commit-before-return, audited repository failure, audit-failure rollback, cancellation-triggered rollback and tenant-context mismatch. Exposes the policy crate's existing bounded overview validator for reuse.
- Exact-head evidence: all six workflows passed on `9109cfd74fefacd57f25b80687bac56df42b7aa2`: Enterprise policy tests on Ubuntu/macOS/Windows; PostgreSQL 16 and 17 jobs; customer-hosted adapter formatting, tests and Clippy; Enterprise CI; Rust dependency audit; CodeQL; SBOM; and security watch. The PR remains unmerged and has no independent review submission.
- PR #451 remains draft/unmerged with no independent review submission. It is a contract/reference flow only: no PostgreSQL driver, pool, listener, production DB adapter or runtime wiring was added; the existing synchronous `OperatorControlPlane` and router path remain unchanged. Do not mark the production transaction boundary complete.
- The next code-owned step after this contract is a customer-configured async PostgreSQL adapter with transaction-local tenant context, rollback-on-cancellation/connection-reuse guarantees, commit ambiguity/idempotency handling and adversarial pool/rollback tests. Production identity, key custody and independent anchor remain separate blockers.


## 20.29 — Cross-repository integration and exact-head release-gate review — 6 December 2026, 19:16 Qatar

### Current default branches
- Public `main`: `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- Enterprise `main`: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- No default-branch commit or merge was made in this integration pass.

### Earlier 6 December workstreams reconciled — do not duplicate
- Public main already contains the 6 Dec baseline. Earlier Public work added native IPC policy classification assertions on PR #591 (later updated by the Public stream), with the broader issue #120 handler matrix still incomplete.
- Public PR #592 adds metadata-minimised selected-folder and document receipts. Exact head `8ff121fc918e770dbc9fcd76bc84354525d767cf`: UJANI CI, CodeQL, SBOM, Android native compatibility, installer-size, IPC parity, filesystem handle-race and security-watch all passed; unsigned preview installers skipped by design. Draft/unmerged, no review submission.
- Public PR #591 exact current head `44a832bc3719ae1d044013a0c7f7fe7ec1dd51c4`: UJANI CI, CodeQL, Android compatibility, SBOM, IPC parity, installer-size and security-watch passed; unsigned preview installers skipped. Draft/unmerged, no review submission.
- Public PR #588 exact current head at review `3de44b4496b225a50234073ba498b0599c333b5f`: CI, CodeQL, SBOM, installer-size and security-watch passed; unsigned preview installers skipped. Draft/unmerged. This register entry is being added to its existing branch; re-run checks for the new head before treating it as validated.
- Enterprise PR #450 exact head `14c15868893d3506ea16233b9b83bfe2de40751a`: Enterprise CI, customer-hosted HTTP adapter, CodeQL, SBOM, Rust dependency audit and security watch passed. It adds a five-second fail-closed anti-rollback provider wait and drops the timed-out future. This is caller-side cancellation only, not proof that an external provider cancelled its server-side operation or that a production anchor exists. Draft/unmerged.
- Enterprise PR #451 exact head `9109cfd74fefacd57f25b80687bac56df42b7aa2`: Enterprise CI, customer-hosted HTTP adapter, CodeQL, SBOM, Rust dependency audit and security watch passed. It adds a provider-neutral async tenant transaction contract with overview/audit/commit ordering and fake-backed rollback tests. It explicitly does not implement a PostgreSQL driver/pool or production composition root. Draft/unmerged.
- Enterprise #448 exact head `6d81c39d8a59a364c985dda5b730a5ce327f3f84`: CI, HTTP adapter, CodeQL, SBOM, RustSec and security-watch passed; async membership interface is not a production membership repository.
- Enterprise #447 exact head `d85c1a729e49fd720d96f4db6526bae382e48271`: Enterprise CI, HTTP adapter, CodeQL, SBOM, RustSec, security-watch and device-authority revocation checks passed. No review submission is recorded; independent SQL/RLS/idempotency review remains a hold.
- Enterprise #449 exact head `252435e627ea1dc8654d9fdda1539f82bf28e709`: CI, CodeQL, SBOM, RustSec, security-watch and device-authority revocation checks passed. Migration 0023 remains dependent on #447; branch-local CI is not combined migration-chain evidence.
- No PR reviewed in this pass has an approving review submission. All implementation PRs above remain draft/unmerged. Passing checks alone are insufficient to merge.

### Integration contract finding
- The common task-contract v1 and model/runtime inventory v2 are the existing narrow cross-product boundaries; preserve their identical schema blobs rather than creating a third abstraction or coupling the applications.
- Compatibility is currently schema-level, not end-to-end protocol interoperability. The legacy Public peer protocol v2 and Enterprise WorkloadManifest v1 remain separate wire formats.
- Remaining semantic integration gates: authenticated device and tenant identity binding; consent from the device owner and organisation bound to the same task digest; explicit data classification and allowed data flow; capability names/version negotiation; CPU/memory/wall-time limits with units and hard maxima; expiry and durable replay admission; monotonic task state; cancellation acknowledgement; signed receipt verification and output digest/result binding.
- Model/runtime inventory v2 remains metadata-only: Public discovers locally installed runtimes/models and leaves selection to the device owner; Enterprise accepts only enrolled/authorised device metadata and exposes minimised capability/resource evidence. Distinguish observed/runtime-reported/catalogue/estimated evidence, confidence and freshness. Never send prompts, files, model contents or private activity. Unknown fields must be safely ignored or rejected per schema policy; stale or unknown evidence cannot authorise placement.

### Ordered master backlog — deduplicated status
1. **P0 — Public IPC command-by-command authorization and denial-before-side-effect:** partial; #591 covers a dispatch path only. Issue #120 remains open.
2. **P0 — Public receipt privacy and integrity:** metadata-minimisation implementation in #592; exact-head CI passed, but review and broader receipt/history integrity audit remain.
3. **P0 — Public filesystem/PDF/Ollama cancellation and platform isolation:** partial. #590 remains unmerged; physical-device, OS isolation and recovery evidence absent.
4. **P0 — Enterprise authenticated production identity and tenant membership persistence:** interface foundations in #448; production OIDC/JWKS and concrete PostgreSQL repository/HTTP composition absent.
5. **P0 — Enterprise transaction/audit integration:** provider-neutral boundary in #451; production database transaction, durable audit append and rollback-on-connection-reuse proof absent.
6. **P0 — Enterprise anti-rollback and key custody:** timeout boundary in #450; real independently administered anchor, verified receipts, protected key provisioning/rotation and recovery absent.
7. **P0 — Enterprise ordered SQL migration chain:** #447 then #449/0023; independent review and combined PostgreSQL 16/17 validation required.
8. **P0 — Enterprise device trust, dual consent, replay-resistant telemetry, transactional lease/revocation, OS isolation and verified execution receipts:** foundations exist but end-to-end production proof is absent; remote execution remains disabled.
9. **P1 — Model intelligence:** shared v2 schema parity exists; Public real installed-model discovery/explicit selection and Enterprise authenticated durable inventory plus service-backed operator projection remain incomplete.
10. **P1 — Public first-use everyday workflow, low-memory fit and signed installers:** implementation/CI partial; installed-device and supported-platform validation outstanding.
11. **P1 — Enterprise operational readiness:** customer deployment, backup/restore, KMS/HSM or OS key custody, crash recovery and independent security review outstanding.

### Release decision and external evidence
- Public is **not release-candidate ready**: complete IPC matrix, PDF isolation/freeze/recovery, Ollama cancellation, filesystem race/permission coverage, privacy/history integrity, supported Linux/Windows/macOS builds and installer execution, signed release pipeline and physical-device regression remain gates.
- Enterprise is **not production-ready** for remote execution: production identity, transactional persistence, dual consent, replay-safe leases, protected key custody, independent anti-rollback, OS isolation, signed/verifiable receipts, failure recovery and independent review remain gates. Remote execution remains disabled.
- Manual/external evidence not supplied by hosted CI: physical Windows/macOS/Linux device tests, installed package execution, OS isolation validation, real Ollama runtime/model discovery, power/thermal/resource behaviour, customer IdP/JWKS and PostgreSQL deployment, KMS/HSM or protected OS key custody, independent anchor provider, backup/restore and incident recovery drills, production signing credentials and independent security review.
- No release was published, no signing credentials were accessed, no branch was deleted, and no unmerged PR was merged.
- Next integration owner: verify new #588 head checks; then exercise task-contract and inventory-v2 positive/negative vectors across both repositories without changing the schema unless a reproducible mismatch is found. Coordinate Public #120 and Enterprise #451/#447/#449 work rather than opening duplicate PRs.


### Integration documentation drift identified during this pass
- The shared model/runtime v2 schema, task-contract v1 schema, shared manifest and shared v2 reference vector are byte-identical on the two default branches (Git blob identities match).
- The two `docs/MODEL-RUNTIME-INVENTORY-V2.md` files are not byte-identical. Public's document includes a **Public AI producer status** section describing local-only v2 emission and digest-bound Ollama metadata joining; Enterprise's copy ends before that section. This is documentation drift, not a schema incompatibility. Keep the Public producer behaviour explicitly local-only and synchronise the explanatory section into Enterprise's contract documentation in the next docs-only integration change; do not imply Enterprise ingests it live.
- The contract documentation explicitly says unknown fields are rejected in v2 (rather than silently ignored). This is a deliberate strict compatibility rule; unknown runtime providers can be retained as metadata but remain unsupported/non-selectable. Do not conflate an unknown provider string with an unknown structural field.
- Shared schemas and vectors prove static contract identity only. No live cross-product transport, authenticated producer-to-consumer ingestion, replay/consent transaction or receipt exchange was exercised in this run.


### Task-contract v1 schema inspection
- The shared task envelope already statically specifies task ID, operation ID/version, sender principal/device, organisation/service audience, issued/expiry timestamps, 256-bit nonce encoding, payload digest/length/media type, data and privacy classifications, required scopes/capabilities, context requirement, bounded CPU/memory/runtime/output limits, network policy/destinations, user consent bound by digest, required organisation-admin and worker-owner approvals, enrolled-device trust requirements and a signature.
- Separate versioned task-status and execution-receipt shapes define monotonic sequence/state, consent-state transitions, worker identity/location, input/output digests and output length, resource usage, consent references, policy version and signature. Thus the shared schema already addresses the requested vocabulary; no duplicate v2 task envelope is justified by this review.
- Runtime gaps remain decisive: a schema cannot authenticate sender/device claims, atomically verify current owner/admin consent, enforce durable nonce replay rejection, bind reservations/leases to expiry and policy generations, prove OS resource limits, or cryptographically verify receipts against production-managed keys. Neither legacy Public peer protocol v2 nor Enterprise WorkloadManifest v1 is thereby made wire-compatible with task-contract v1.


## 20.23 — Public unknown-command dispatch denial and Enterprise transaction timeouts — 7 December 2026

### Live default branches at start of this run
- Public main: `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- Enterprise main: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- Neither default branch was changed during this run.

### Public AI — IPC authorization
- Extended existing PR #591 rather than opening a duplicate. Commit `4bb44c208caaf17064c940935f05bc2e8af6f0c0` moves explicit command-policy lookup into a typed dispatch wrapper; an unknown/unregistered native command is denied before its handler closure can execute.
- Added a regression asserting that the handler side-effect closure is not invoked for an unknown command.
- Exact-head evidence: policy manifest parity, workflow lint, TypeScript build, frontend dependency audit and security-sensitive change watch passed on `4bb44c208caaf17064c940935f05bc2e8af6f0c0`. Rust/native tests, cross-platform builds, dependency audit and SBOM were still running at register update. CodeQL completed with a NEUTRAL conclusion because GitHub reported that the configured `/language:rust` analysis was not found on the PR comparison; treat this as unverified, not passed. Unsigned preview installers were skipped by design.
- #591 remains draft and unmerged. This closes only the global unknown-command denial gap; it does not close #120's command-specific capability, consent, filesystem scope, cancellation, resource-limit or receipt requirements.

### Enterprise AI — transaction reliability
- Extended existing PR #451 rather than creating a competing transaction layer. Commit `1c28610e7f4f46fc54929ea62456b24b8ae5b4cc` added bounded five-second timeouts around transaction begin, overview read, audit append and commit. Read/audit timeout drops the uncommitted transaction for adapter rollback; commit timeout is represented separately as an ambiguous outcome and is never reported as success.
- Added a regression for a stalled overview read that must time out and drop the transaction for rollback.
- Initial HTTP-adapter CI failed only at `cargo fmt --check`; the log showed two line-wrap differences. Corrected with commit `360a9a09557f8d010306344c2209fef8b2e3b607`. New-head SBOM and security-change checks were queued at the time of this update; full exact-head CI, CodeQL, RustSec and PostgreSQL jobs were not yet verified.
- #451 remains draft and unmerged. This remains a provider-neutral transaction contract, not a production PostgreSQL driver, pool, repository or service composition root. Adapter rollback-on-drop and commit-ambiguity behavior still require real PostgreSQL integration tests.

### Cross-repository integration and regression status
- No shared schema change was needed: the prior audit confirmed matching task-contract v1, model/runtime inventory v2, contract manifest and reference-vector blobs on both main branches. This run did not change those schemas.
- Public and Enterprise remain standalone; neither depends on the other. No prompts or private model content are exchanged.
- Existing PRs were reused; no duplicate branches were created, no PR was merged, no branch was deleted, no release was published, and Enterprise remote execution remains disabled.
- Physical-device, installed-package, signed-installer, customer IdP, protected KMS/HSM, independently administered anchor, production PostgreSQL deployment, backup/restore and customer-lab tests remain NOT RUN or externally blocked.

### Next ordered engineering actions
1. Complete exact-head CI and fix any real compile/test failures on Public #591 and Enterprise #451.
2. Public: continue #120's per-command handler audit, starting with external transfer/model installation and persistent history/cache mutations; preserve privacy-aware receipt semantics.
3. Enterprise: implement the concrete customer-hosted PostgreSQL transaction adapter and audit sink, including transaction-local tenant context, cancellation rollback, idempotent audit event identity and commit ambiguity recovery.
4. Validate Enterprise migration 0022 → 0023 on PostgreSQL 16 and 17 before considering #447/#449 integration.
5. Re-run shared task-contract/model-inventory compatibility vectors and preserve the current identical schema versions.


## 20.24 — Parallel receipt and transaction hardening — 7 December 2026

### Public AI — receipt reservation integrity
- Extended existing PR #592, branch `fix/folder-import-receipt-metadata-20261206`, with commit `8277097cb47b57a3fb009ad44c98d14f9fc55f54`.
- Fixed a preflight reservation leak in `execute_cloud_ai_task`: a duplicate active task identifier previously returned after receipt-slot reservation without consuming the slot. The duplicate path now writes a metadata-only Failed outcome receipt before returning. It does not add prompt text, API keys, provider host, document content or content hashes.
- Exact-head checks: React TypeScript build, frontend dependency audit, IPC policy/security manifest parity and sensitive-change inspection passed. Rust tests, lint, CodeQL, SBOM, handle-race regression jobs, Android and native platform builds/installers were queued or running at update time. Unsigned preview installers remain intentionally skipped. PR #592 remains draft.

### Enterprise AI — transaction failure-path regression
- Extended existing PR #451, branch `feat/async-tenant-transaction-boundary-20261206`, with commit `39e918fd325fb91e5b32d8c7238479671b6b4f6f`.
- Added regressions for stalled audit append, explicit ambiguous commit result, and stalled commit timeout. These assert no successful overview is returned when audit/commit certainty is absent and the uncommitted test transaction is dropped for rollback.
- Test builds use a 25 ms transaction timeout for fast deterministic tests; production remains five seconds. This changes only test timing, not production timeout policy.
- Exact-head Rust test, dependency, RustSec, SBOM, CodeQL, Linux/macOS/Windows policy and PostgreSQL 16/17 jobs were queued/running at update time. No exact-head green result is claimed. PR #451 remains draft.

### Verification and integration
- No default branch was modified. Public main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`; Enterprise main remains `f008dbb45f2d0138cc64872cb883aac32b58fa71` at this reconciliation.
- Both changes extend existing PRs; no duplicate branch, merge, release or branch deletion was made.
- The existing task-contract v1 and model/runtime inventory v2 were not changed. Public and Enterprise remain standalone; Enterprise remote execution remains disabled.
- Production PostgreSQL adapter, database rollback-on-connection-reuse, commit ambiguity/idempotency recovery, actual device execution, signed installers and customer deployment tests remain open.

### Next ordered hardening actions
1. Complete exact-head CI for Public #592 and Enterprise #451; fix only evidence-backed failures.
2. Public: audit cloud transfer and model-install preflight for receipt-slot lifecycle, duplicate task handling, cancellation and network-dispatch ordering; continue per-command handler authorization.
3. Enterprise: implement and test concrete PostgreSQL transaction/audit adapter, including rollback-before-pool-reuse and idempotent commit outcome reconciliation.
4. Enterprise: validate migration 0022 then 0023 on PostgreSQL 16 and 17; keep runtime-role delegation blocked.
5. Re-run shared contract/model inventory compatibility and stale/revoked evidence tests.


## 20.32 — Parallel receipt and transaction regression hardening — 7 December 2026

### Current default branches
- Public `main`: `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- Enterprise `main`: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- Neither default branch was modified in this batch.

### Public AI — cloud preflight receipt lifecycle guard
- Extended existing PR #592, branch `fix/folder-import-receipt-metadata-20261206`, with:
  - `0fb4b666e8dccdf6f11e4895ea860700df091252`: initial source-order guard addition.
  - `fe6babd1b5df907952b96f824c744aa87c00e747`: corrected the guard's regular expression.
  - `50fedee6892d3477f28603fc1002797e51525b46`: narrowed source extraction to the actual `execute_cloud_ai_task` body after the first guard run exposed a false positive from helper code following the command.
- The guard checks that every `return Err(...)` after cloud receipt-slot reservation invokes `record_cloud_preflight_outcome`. This is a source-order regression guard, not a runtime or SQLite atomicity proof.
- On latest head `50fedee6892d3477f28603fc1002797e51525b46`, passed: Rust core tests, React/TypeScript build, workflow lint, IPC policy/security manifest parity and sensitive-change inspection. Rust lint, Rust/frontend dependency audits, Linux/macOS/Windows native tests, handle-race tests, CodeQL language jobs, SBOM, Android compatibility and installer builds were running or queued at the latest check. Unsigned preview installers were skipped by design. GitHub's separate aggregate CodeQL status was `neutral` because `/language:rust` configured on main was not found in the PR comparison; treat it as unverified, not passed.
- The IPC guard failed on preceding head `fe6babd1b5df907952b96f824c744aa87c00e747` because it extracted code beyond the command and falsely matched later helper returns. The scope was corrected in `50fedee...`; the corrected-head parity check was queued at register time.
- Earlier Public implementation head `8277097cb47b57a3fb009ad44c98d14f9fc55f54` had all nine workflow runs pass, including native tests, CodeQL, SBOM, IPC parity, handle-race, Android and installer-size. The newer guard commit requires its own exact-head evidence.
- PR #592 remains draft/unmerged. Issue #120 remains open; command-specific capability, consent, filesystem-scope, cancellation and runtime denial evidence are not complete.

### Enterprise AI — transaction boundary formatting and exact-head verification
- Extended existing PR #451, branch `feat/async-tenant-transaction-boundary-20261206`, with commit `a61255675b886d92d6779ca428f9177b22fd86e5`.
- The preceding head `39e918fd325fb91e5b32d8c7238479671b6b4f6f` failed the customer-hosted adapter formatting step: rustfmt requested two expression line-wrap changes. The new commit applies those formatting corrections without changing behavior.
- On latest head `a61255675b886d92d6779ca428f9177b22fd86e5`: Enterprise CI, PostgreSQL 16 and 17 tenant-isolation jobs, Linux/macOS/Windows policy tests, customer-hosted HTTP adapter formatting/tests/Clippy, Rust dependency audit, RustSec advisory audit, SBOM and security-sensitive change watch passed. Rust CodeQL analysis remained in progress; no full CodeQL green result is claimed.
- This remains a provider-neutral async transaction contract and fake-backed failure-path tests, not a production PostgreSQL driver, pool, repository or service composition root. Production rollback-before-pool-reuse, idempotent audit event identity and commit-ambiguity recovery remain open.

### Cross-repository and release gates
- Shared task-contract v1 and model/runtime inventory v2 schemas were not changed. No schema change was justified by this batch.
- Public and Enterprise remain independently deployable; no cross-app runtime dependency or private prompt/model-content exchange was introduced.
- No default branch was changed; no PR was merged; no branch was deleted; no release was published. Enterprise remote execution remains disabled.
- Physical-device, signed-installer, customer PostgreSQL deployment, production identity, protected key custody, independent anti-rollback anchor, backup/restore and independent security review remain external or unverified gates.

### Next sequence
1. Finish exact-head Public #592 checks and fix any real regression from the new receipt lifecycle guard.
2. Finish exact-head Enterprise #451 CodeQL and dependency audits; keep the PR draft until independent review and required gates are met.
3. Continue Public #120 command-by-command denial-before-side-effect coverage, including local state/history mutation and cloud transfer cancellation.
4. Do not introduce a speculative PostgreSQL adapter until the customer-hosted persistence composition path and schema ownership are defined; then implement transaction-local tenant context, cancellation rollback, idempotent audit append and commit-outcome reconciliation together.
5. Reconcile the model/runtime inventory documentation drift separately without changing the shared schema or implying live cross-product ingestion.


## 20.33 — Issue #120 receipt gate and issue #70 PDF reliability review — 7 December 2026

### Issue #120 — local persistent-state receipt gate
- Extended existing PR #592 on branch `fix/folder-import-receipt-metadata-20261206`; latest commit `560e564b8104277753979224816cc7d658d25e72`.
- Added `run_after_receipt_reservation` to `with_local_state_receipt`. The helper reserves receipt capacity first and invokes the mutation closure only after reservation succeeds. Reservation failure returns before the closure can run; operation errors are preserved so a failure receipt can be written.
- Added tests `receipt_reservation_failure_prevents_the_state_change_closure` and `reserved_state_change_runs_once_and_preserves_failure_for_receipt_recording`.
- Extended `scripts/check_sensitive_command_receipts.py` to require the wrapper wiring and both tests. The first exact-head run found a checker path error (the tests are in `lib.rs`, not `history.rs`); commit `560e564...` corrects the test lookup. This was a checker failure, not a Rust test assertion failure.
- Exact-head workflows for `560e564b8104277753979224816cc7d658d25e72` are queued/pending. No latest-head pass is claimed.
- Issue #120 remains open: no claim of complete per-command runtime authorization, alternate invocation coverage, full negative-test matrix, or model-download receipt completion.

### Issue #70 — PDF/UI reliability review handoff
- Existing PR #590 head `f3534c3fa22530c4b5765d5b2eeae14631624a73` passed all applicable hosted CI checks: Linux/Windows/macOS native tests; Rust lint/dependency audit; frontend audit and TypeScript build; workflow lint; Rust and JS/TS CodeQL; Android ARM64 compatibility; SBOM; IPC policy parity; sensitive-change inspection; and Windows/macOS/Linux installer builds. Unsigned preview installers were skipped by design.
- PR #590 was marked ready for independent review; it changes PDF capability reporting to fail closed on Windows/macOS/Android, leaves Linux Unknown pending device probes, and enforces the active cancellation token plus 30-second bound around PDF decode.
- No PDF execution was enabled on unsupported platforms. Hosted checks do not prove installed-package behavior or physical-device isolation.
- Issue #70 remains open. Installed-package B-01–B-10 and D-01–D-07 remain NOT RUN; Linux device enforcement, cancellation/recovery, navigation responsiveness and the reported freeze remain unverified without real-device evidence and a reproducible trace.

### Cross-issue constraints
- No default branch changed; no PR merged; no release published.
- #120 and #70 are Public AI issues. Enterprise was not modified in this issue-focused batch.
- Preserve the current model-download hard-disable and unsupported-platform PDF fail-closed behavior. Do not claim a device test or security boundary that has not been demonstrated.


## 20.34 — Exact-head compile failure correction and next implementation gate — 7 December 2026

### Public AI — PR #592 / issue #120
- Latest source correction: `fb4301608f949171e7eb9fd0260ab977c824d452` on `fix/folder-import-receipt-metadata-20261206`.
- Exact-head CI on predecessor `560e564b8104277753979224816cc7d658d25e72` failed because `pub(crate)` preceded a documentation comment rather than a Rust item. The parser failure propagated to Android ARM64 compilation, Linux/macOS/Windows native and handle-race jobs, Rust lint, PDF sidecar staging and installer builds. These are cascading compile failures from one source defect; do not count them as distinct platform defects.
- The correction removes the misplaced visibility token and stale duplicate doc comment. The helper remains private to its module. Exact-head CI on `fb4301608f949171e7eb9fd0260ab977c824d452` must pass before the correction is verified.
- No runtime command-by-command authorization or denial-before-side-effect coverage is claimed complete. After CI, continue handler-level negative tests for persistent history/cache mutations, cloud dispatch/cancellation and model-download receipt lifecycle. Preserve fail-closed behavior.

### Public AI — issue #70 / PR #590
- PR #590 remains ready for independent review with its prior exact-head hosted checks green. Device-installed PDF, navigation and recovery checks remain NOT RUN; no root cause for the reported UI freeze is established.

### Enterprise AI — PR #451
- Exact head `a61255675b886d92d6779ca428f9177b22fd86e5` has all listed workflows green, including Enterprise CI, PostgreSQL 16/17 tenant-isolation jobs, platform policy tests, HTTP adapter tests/Clippy, dependency and RustSec audits, SBOM, CodeQL and security-sensitive change watch.
- This is still a provider-neutral transaction contract with fake-backed tests. Production PostgreSQL driver/pool/repository composition, rollback-before-pool-reuse, idempotent audit append and commit-ambiguity reconciliation remain pending. Do not infer production database readiness.

### Register and release discipline
- This section records source/CI evidence only; no default branch change, merge or release occurred.
- No human/device/customer-deployment evidence is available. Keep those as explicit verification gates rather than silently treating them as completed or blocking further automatable work.


## 20.35 — Receipt result type lint hardening — 7 December 2026

### Public AI — PR #592 / issue #120
- Exact-head checks on `fb4301608f949171e7eb9fd0260ab977c824d452`: Rust core tests, Linux/macOS native tests, Android ARM64 compile, handle-race tests, Rust dependency audit, frontend build/audit, CodeQL, SBOM, IPC policy parity and security-sensitive change watch completed successfully.
- Rust lint failed solely on Clippy `type_complexity` for the nested receipt reservation return type at `src/lib.rs:2198`. The helper behavior tests passed; this was a type-signature maintainability/lint failure.
- Refactored the nested type into named aliases `ReceiptExecutionOutcome<T>` and `ReceiptReservationResult<R, T>` in commit `8fecbd8fe7cdb10b42c161dcfe91629ddaf82064`. Exact-head CI is pending; no pass is claimed for this commit yet.
- Windows native and installer-size audit were still in progress on the prior head. Check the latest head before status reporting.
- Issue #120 remains open. Command-by-command capability/consent authorization and denial-before-side-effect tests for persistent history/cache and cloud dispatch remain pending.

### Verification boundaries
- PR #590 / issue #70 and Enterprise PR #451 evidence remains as recorded in section 20.34.
- No default branch change, merge or release occurred. No human/device verification is claimed.


## 20.36 — Command-order hardening and task-match integration reconciliation — 7 December 2026

### Public AI — PR #592 / issue #120
- Added source-order tests in history.rs commit `1db10b71d43ef5a9b4ea193717b6173a038a67fe`: history enable native consent before receipt/storage mutation; history save validation and disabled preflight before receipt; destructive delete/clear consent before receipt and deletion.
- Added cache-clear ordering test in commit `9489d2294e711fc7b5af3d1dc49a54bdb1edf396`: native consent → receipt → immediate SQLite transaction → all three cache tables deleted → commit.
- Exact-head CI for `9489d2294e711fc7b5af3d1dc49a54bdb1edf396` was queued/running at update time; no pass claimed. Source-order tests do not prove Tauri runtime authorization or every alternate invocation path.
- The receipt type alias Clippy correction is included in the history/cache branch. Continue checking Rust lint, Windows/macOS/Linux native jobs, Android, installers, CodeQL, SBOM and handle-race results on the latest exact head.

### Enterprise AI — PR #451
- Added three more transaction fail-closed tests in `03e6756e0a073ed6f4c60343d11829c22da79c3b`: expired principal rejection before transaction begin; cross-tenant overview audited/committed but not returned; definite commit failure returns no overview and drops the transaction.
- Prior exact-head workflows were green at `a61255675b886d92d6779ca428f9177b22fd86e5`; the new test commit requires its own exact-head CI. Production PostgreSQL adapter, real OIDC, durable repository composition, and rollback-before-pool-reuse integration remain unimplemented.

### Enterprise AI — issue #257 task-match reconciliation
- Main already contains the typed Rust matcher, session-derived operator service method, opt-in bounded Axum route and operator-console UI/response validation. The route is disabled in the default router and only available when a host injects the service.
- Updated issue #257 to distinguish this implemented read-only slice from remaining production OIDC/host wiring, authenticated telemetry and durable inventory persistence. No admission, lease or execution authority is implied.

### Verification boundaries
- No default branch changed; no PR merged; no release published. Human/customer device tests remain unrun.


## 20.37 — Enterprise transaction-test formatting follow-up — 7 December 2026

- Enterprise PR #451 added expired-principal, cross-tenant overview and definite commit-failure tests in `03e6756e0a073ed6f4c60343d11829c22da79c3b`.
- The first new exact-head adapter run failed at rustfmt only; Rust tests and Clippy were skipped. Corrected the two assertion wraps and trailing whitespace in `d6b29a7b2558e0b771dda0c2adfd55bffcd30fe8`.
- Exact-head CI for `d6b29a7b2558e0b771dda0c2adfd55bffcd30fe8` remains pending. The earlier PR #451 green workflows do not validate this new test commit.
- Public #592 at `9489d2294e711fc7b5af3d1dc49a54bdb1edf396` has Rust core tests and frontend build/audit passing; desktop Clippy, native platform jobs, Android, installer size, CodeQL, SBOM and handle-race workflows were queued/running. Do not report all-green.


## 20.38 — Latest exact-head CI refresh — 7 December 2026

### Public AI — PR #592 / issue #120
- Latest head `9489d2294e711fc7b5af3d1dc49a54bdb1edf396` passed React TypeScript build, Rust core/workspace tests (including new history/cache source-order regressions), Rust lint, frontend dependency audit, workflow lint, SBOM, IPC policy/manifest parity and security-sensitive change watch.
- Linux/macOS handle-race checks passed; Windows handle-race remained in progress. Linux/macOS/Windows native tests, Android compatibility, Rust dependency audit, installer-size audit and CodeQL remained in progress. No full-green claim.
- Source-order tests do not prove runtime native dialog behavior or all alternate invocation paths. Issue #120 remains open for command-by-command runtime authorization, history/cache receipt lifecycle and cloud dispatch coverage.

### Enterprise AI — PR #451
- New test commit `03e6756e0a073ed6f4c60343d11829c22da79c3b` initially failed only at rustfmt; tests and Clippy were skipped on that commit.
- Exact rustfmt changes were applied in `d6b29a7b2558e0b771dda0c2adfd55bffcd30fe8`. New exact-head workflows were queued at latest refresh; no pass claimed.
- The added tests cover expired principal, cross-tenant overview rejection and definite commit failure. Production adapter and OIDC remain blocked by actual integration dependencies.


## 20.39 — Enterprise transaction-test final formatting correction — 7 December 2026

- The Enterprise #451 exact-head adapter workflow at `d6b29a7b2558e0b771dda0c2adfd55bffcd30fe8` still failed only at rustfmt: one event-order assertion needed multiline formatting and the final blank line needed removal. Tests and Clippy were skipped.
- Applied the exact remaining rustfmt diff in `b9760067490bd563a88e9a780c9cb5cefbb1489c`; no test semantics changed. New exact-head CI is pending.
- Public #592 remains at `9489d2294e711fc7b5af3d1dc49a54bdb1edf396`; Rust lint/core tests and frontend checks passed. Native platform tests, handle-race Windows, Android, installer-size and CodeQL remained in progress at latest refresh.


## 20.40 — Cloud transfer dispatch-order regression — 7 December 2026

- Added a source-order regression in Public #592 / `apps/desktop/src-tauri/src/lib.rs` commit `a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133`: reserve metadata receipt → evaluate registered external-transfer policy → validate request → obtain native one-time consent → reserve cloud tokens → invoke provider gateway.
- The test also requires explicit RequireReview/Deny branches, no-dispatch denial messaging and the dispatch-start boundary marker.
- This is static source-order regression coverage only. It does not invoke a real provider or verify native dialog runtime behavior. Exact-head CI is pending.
- Existing model-download path remains deliberately disabled until artifact digest/licence/size and Ollama model-store path/free-space evidence can be verified; no bypass was introduced.


## 20.41 — Latest Public cloud and Enterprise adapter validation — 7 December 2026

### Public AI — PR #592 / issue #120
- Latest head `a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133` adds the cloud transfer order regression: receipt reservation → transfer policy decision → request validation → native consent → cloud token budget → provider dispatch. Exact-head workflows have started; main CI/handle-race were queued at first refresh, Android/SBOM/CodeQL running. Do not transfer prior-head results.
- Prior head `9489d2294e711fc7b5af3d1dc49a54bdb1edf396` passed Rust core tests, Rust lint, frontend build/audit, workflow lint, SBOM, IPC parity and security watch; native platform jobs and other workflows were still running. These results are predecessor evidence only.

### Enterprise AI — PR #451
- Exact head `b9760067490bd563a88e9a780c9cb5cefbb1489c` now passes customer-hosted HTTP adapter workflow: rustfmt, isolated HTTP tests and Clippy all green.
- Enterprise Ubuntu/macOS policy tests passed; Windows policy and PostgreSQL 16/17 tenant-isolation jobs remained in progress. CodeQL and Rust dependency audit remained in progress. No PR-wide green claim.
- Production PostgreSQL adapter, OIDC provider integration, durable inventory repository and customer-host deployment remain pending.


## 20.42 — Final refresh: Enterprise CI completed; Public latest head pending — 7 December 2026

- Enterprise PR #451 exact head `b9760067490bd563a88e9a780c9cb5cefbb1489c`: Enterprise CI completed successfully, including Linux/Windows/macOS policy tests and PostgreSQL 16/17 tenant-isolation jobs. Enterprise SBOM and security-sensitive change watch passed. Customer-hosted HTTP adapter test job passed rustfmt, isolated HTTP tests and Clippy; its dependency-audit job remained in progress. CodeQL and Rust dependency security audit remained in progress.
- Public PR #592 exact head `a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133`: IPC policy/manifest parity and security-sensitive change watch passed; CI was queued, Android, SBOM, CodeQL, handle-race and installer-size workflows were running/in progress. No latest-head full pass claimed.
- Register PR #588 own CI remains pending; no merge or release occurred.


## 20.43 — Feature deduplication and canonical readiness evidence consolidation — 7 December 2026

### Public AI — overlapping PR/feature audit
- Confirmed PR #563 is merged; it owns local inference preflight/history receipt privacy and ordering changes. PR #580 is merged and supersedes closed, unmerged PR #562 for the local-only document workflow gate. Do not reimplement these capabilities in a new branch.
- PR #546 is still open and contains a distinct folder-import performance improvement: analysis-only imports avoid an unnecessary Ollama health probe, while model-backed imports derive availability from the bounded capability snapshot. The same PR also changes the IPC source-order checker, which overlaps the later #563 checker changes. Preserve the unique performance change, but reconcile the checker against current main before merge; do not cherry-pick the old checker wholesale or create another checker.
- The mainline folder-import handler still performs a separate `ollama::is_available()` call for model-backed imports and does a full capability snapshot for analysis-only imports. Thus the #546 optimization is not already present in main. It remains a valid candidate, but only after a fresh-main exact-head CI run and review of the combined checker changes.
- Public #589 read-only peer listing is a separate command-side-effect fix; it is not a duplicate of #591's central dispatch denial gate or #592's receipt reservation helper. Keep their scopes distinct.
- Next code priority remains #120: complete per-command authorization and denial-before-side-effect tests. Do not create a second receipt framework, policy manifest, or source-order checker.

### Enterprise AI — overlapping customer-lab readiness PRs
- PR #439 already contains the stronger canonical implementation: schema-versioned evidence manifest, duplicate/unknown control rejection, SHA-256 syntax, freshness/provenance checks, and a trusted artifact-verifier callback that fails closed when absent.
- PR #440 independently reintroduced a set-only `REQUIRED_EVIDENCE`/ `lab_ready` gate and overlapping documentation/tests. Its set-only gate is weaker and must not become a second readiness authority.
- Consolidated the additional controls from #440 into #439's manifest contract in commits `7999226e4cd14c4dddac147ec5cb89accef51ed9` and `25beb0df9cd25f1a9c4131a5fcaf97dba6c88975`. Added mandatory evidence IDs for secure HTTP session/CSRF/origin headers, connection-pool tenant-context cleanup, consent-withdrawal lease revocation, operational rollback recovery, resource admission/owner opt-out, and device identity/revocation. Added a regression that removes each control in turn and requires readiness to fail.
- PR #440 is now redundant in its current form. Keep it unmerged; its useful missing control concepts have been ported to #439. Do not run two separate readiness gates or merge #440 as an independent feature.
- PR #439 remains subject to exact-head CI, independent review, trusted artifact verification and real customer evidence. Its structural validator is not cryptographic authentication and does not establish production readiness.

### Product-level duplicate-feature review
- Public's duplicate-file, large-file and recent-file views are related but not identical: they answer different questions and should remain one coherent File Insights area, not be cloned into separate competing file managers. They are metadata/preview tools; destructive actions require explicit confirmation.
- Public file search, folder import and PDF extraction are distinct workflows with overlapping filesystem boundaries. Reuse the bounded walker, cancellation and capability-preflight helpers where their semantics match; do not create parallel filesystem permission systems.
- Public's local model catalogue, installed-model inventory and task-fit recommendation are related but have different roles (catalogue claims vs installed runtime facts vs advisory selection). Keep them separate in data meaning but share one evidence/freshness policy; never infer installed status from catalogue metadata.
- Enterprise telemetry, capacity admission and lease lifecycle are related stages of one control-plane workflow, not three independent schedulers. Keep a single transactional authority and avoid parallel reservation ledgers.
- Enterprise audit hash-chain and external monotonic anchor are complementary, not duplicate: the DB chain detects ordinary row/order tampering; the independently administered anchor is needed for rollback/fork evidence.
- Enterprise readiness manifest (#439) and customer-lab acceptance checklist (#440) should be one manifest-driven gate, not two independently maintained lists.

### Exact change and validation boundary
- Enterprise PR #439 branch `feat/control-plane-operational-evidence-20261205` now includes the consolidated required-control set and negative tests. New head: `25beb0df9cd25f1a9c4131a5fcaf97dba6c88975`; exact-head CI must run before considering it verified.
- Public register branch includes this reconciliation only; no Public runtime code changed in this pass. PR #546 remains open and is not marked complete.
- No PR merged or closed, no branch deleted, no default branch changed, and no execution authority enabled.


## 20.44 — Fresh-main Enterprise readiness consolidation — 7 December 2026

- PR #439's enhanced manifest branch was 4 commits behind and 13 ahead of current Enterprise main (diverged). Rather than merge an old branch with unrelated mainline changes, created fresh-main PR #452: [consolidate customer-lab readiness into one evidence manifest](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/452).
- PR #452 branch `feat/canonical-customer-lab-evidence-20261207` starts from current main and carries the manifest-driven validator, fail-closed trusted verifier, consolidated 25-control set, negative tests, deployment documentation and empty template. Latest head: `ad087a9292b2b1451aedf8938e2a1c07211c6131`.
- PR #439 and #440 are marked superseded in their descriptions and must not be merged independently. They remain open for maintainers to close after #452 review; no branch was deleted.
- PR #452 exact-head Rust dependency audit and SBOM workflows were queued at first refresh. No green CI claim. Other CI/independent review must be checked before merge.
- Public PR #546 is also diverged (15 ahead / 11 behind current main). Its folder-import performance improvement is not present on main, but its IPC checker changes overlap later code. Reconcile only the distinct optimization onto fresh main and re-run full IPC parity/CI; do not merge the stale branch as-is.
- Public PR #592 exact head `a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133` now has all 23 check runs completed successfully, including Rust core, Windows native, CodeQL, SBOM, IPC parity, handle-race, installer-size, and main CI. Unsigned preview installers were skipped by design. This is hosted CI evidence, not physical-device verification.


## 20.45 — Fresh-main folder-import optimization and exact CI refresh — 7 December 2026

### Public AI — PR #593 replaces stale #546
- Current main did not contain PR #546's useful folder-import optimization: analysis-only imports still performed the full model-runtime probe, and model-backed imports performed a separate Ollama health request after the capability snapshot.
- Created fresh-main PR #593, branch `perf/folder-import-snapshot-reuse-20261207`, latest code head `a536b78e033f3a137a0ce22612f56f17d79c021b`. It reuses the existing bounded capability snapshot, skips runtime discovery for analysis-only import, revalidates after the native picker, uses the refreshed runtime state for summarization, and rejects conflicting duplicate `ollama.local` capability records.
- Ported only the needed checker/test changes: the command guard accepts the factored helper; the IPC source-order guard matches repeated markers as distinct sequential occurrences; receipt guard expects the same model-aware snapshot helper. No second folder-import handler, capability registry or IPC checker was introduced.
- PR #546 is marked superseded by #593. It remains open/unmerged for maintainers to close after #593 review; it is 11 commits behind/diverged and must not be merged independently.
- PR #593 exact-head workflows were queued at first refresh: CI, IPC policy parity, CodeQL, handle-race, installer-size and security watch. No pass is claimed yet.

### Enterprise AI — PR #452 validation refresh
- Fresh-main readiness consolidation PR #452 head `ad087a9292b2b1451aedf8938e2a1c07211c6131`: Enterprise CI, SBOM, Rust dependency audit and security-sensitive change watch completed successfully. CodeQL remained in progress at latest refresh.
- Windows policy tests and PostgreSQL 16/17 isolation jobs are included in the completed Enterprise CI run. These are hosted engineering checks, not production OIDC, customer deployment or key-custody evidence.
- PRs #439/#440 remain superseded and unmerged; #452 is the only candidate readiness gate.

### Register status
- Latest register commit before this section: `88de81612a382d5f57c71fa69042a039bb71838f`.
- No main branch changed, no PR merged or closed, and no branch deleted. Remote execution remains disabled.


## 20.46 — Public #593 IPC checker correction and Enterprise #452 final CI — 7 December 2026

### Public AI — PR #593
- First exact-head parity run on `a536b78e033f3a137a0ce22612f56f17d79c021b` passed command inventory/policy/manifest parity but failed the sensitive-boundary checker because its helper extractor searched for a literal escaped newline rather than the source newline delimiter. The failure was in the newly added checker, not the folder-import Rust code.
- Corrected the helper boundary in commit `b03270107f5a7ef0b35db4c4a57e7673bddeb794`. This commit changes only the checker extraction string; no runtime behavior changed.
- On the corrected head, the first refresh showed SBOM, handle-race, IPC parity and sensitive-change workflows queued, macOS handle-race in progress, and the unsigned preview installer workflow skipped by design. No pass is claimed for the corrected head yet.
- The earlier failed parity run is retained as evidence; do not hide it. The correction must be validated by a successful exact-head IPC parity run and remaining CI.

### Enterprise AI — PR #452
- Exact head `ad087a9292b2b1451aedf8938e2a1c07211c6131`: all 10 hosted check runs completed successfully, including Linux/Windows/macOS policy tests, PostgreSQL 16/17 tenant-isolation jobs, RustSec advisory audit, SBOM, CodeQL and security-sensitive change watch.
- This verifies the consolidated manifest/test/documentation change at hosted CI level. It does not supply real customer artifacts, authenticate external evidence, deploy OIDC/JWKS or PostgreSQL adapters, or establish production readiness.
- PR #452 remains draft and requires independent review; PRs #439/#440 remain marked superseded and must not be merged independently.

### No merge/release
- No default branch changed, no PR merged or closed, and no branch deleted. No execution authority was enabled.


## 20.47 — Corrected Public #593 parity check — 7 December 2026

- Corrected head `b03270107f5a7ef0b35db4c4a57e7673bddeb794` now passes Native IPC policy/manifest parity. The earlier failed checker-boundary run is superseded by this exact-head pass and remains recorded in 20.46 as the initial defect/correction history.
- At latest refresh, React TypeScript build and frontend dependency audit passed; security-sensitive change watch and IPC parity passed; unsigned preview installer was skipped by design. Rust core tests, Rust lint/dependency audit, native Linux/Windows/macOS, Android compile, Rust/JS CodeQL, SBOM, handle-race and installer builds were still queued or in progress.
- Do not mark PR #593 CI-green yet. Recheck all exact-head workflows before review readiness.
- Enterprise PR #452 remains fully hosted-CI green at its recorded exact head. Both PRs remain draft; no merge/release occurred.


## 20.48 — Public #593 corrected-head partial validation refresh — 7 December 2026

- Corrected head `b03270107f5a7ef0b35db4c4a57e7673bddeb794`: Rust core tests, React TypeScript build, frontend dependency audit, workflow lint, JS/TS CodeQL, IPC policy/manifest parity, security-sensitive change watch and macOS handle-race passed.
- Rust lint, Rust dependency audit, Rust CodeQL, Linux/Windows/macOS native tests, Android compile, Linux/Windows handle-race and all three installer builds remained in progress at this refresh. Unsigned preview installers were skipped by design. No full CI-green claim.
- Enterprise PR #452 remains all 10 hosted checks green at `ad087a9292b2b1451aedf8938e2a1c07211c6131`.
- PR #593 remains draft pending exact-head CI completion and independent review; no merge/release.


## 20.49 — Public #593 cancellation-guard regression correction — 7 December 2026

- Exact-head CI on corrected helper-extractor commit `b03270107f5a7ef0b35db4c4a57e7673bddeb794` passed IPC policy/manifest parity, Rust lint, Rust dependency audit, CodeQL, SBOM, Android compatibility, workflow lint, frontend build/audit and security-sensitive change watch, but the Rust core test job failed on Linux, macOS and Windows.
- All three platform failures were the same source-order regression assertion in `apps/desktop/src-tauri/src/lib.rs`: it still expected the old `get_capability_snapshot_for_task` call after the folder-import capability logic had been factored into `folder_import_capability_snapshot`. The failure is a stale test marker, not evidence of a runtime failure; the guard must still pass before the change is accepted.
- Updated that one assertion on the #593 branch in commit `a4ca2fa50e2405115067b0dd18ad98e44df704d2` to look for the extracted helper. No runtime behavior, policy, or permissions changed.
- Exact-head workflows for `a4ca2fa50e2405115067b0dd18ad98e44df704d2` were not yet visible at the time of this register update. Do not transfer predecessor green checks; #593 remains draft and unverified pending fresh exact-head CI and independent review.
- Enterprise #452 remains hosted-CI green at `ad087a9292b2b1451aedf8938e2a1c07211c6131`; this validates the manifest validator/tests, not production identity, PostgreSQL adapter, protected key custody, independent anchor or customer deployment.
- Enterprise #451 latest recorded head `b9760067490bd563a88e9a780c9cb5cefbb1489c` has six hosted workflows green, including customer-hosted HTTP adapter formatting/tests/Clippy, Enterprise CI, PostgreSQL dependency/security audit, CodeQL, SBOM and security watch. This is still a provider-neutral transaction contract, not a production PostgreSQL/OIDC deployment.
- No PR was merged and no release, remote execution, or Collective Defence activation occurred.


## 20.50 — Public #120 scoped-read classification and cross-repository deduplication — 7 December 2026

- Continued the existing Public IPC denial-before-dispatch PR #591, rather than creating a parallel implementation. Head `a96fc10f6eea92b42ce95140c327516fd59e02a7` reclassifies `list_recent_local_searches`, `list_execution_receipts` and `list_task_history` as `ScopedLocalRead`, with a regression test pinning those classifications. These commands disclose user-owned local data; a broad read-only or mutation label was misleading. Exact-head workflows for this new head were not visible at refresh; no pass claimed.
- PR #591's existing closure-based tests verify that unknown commands, untrusted windows/origins and disabled peer-preview commands do not invoke the native handler, and that allowed dispatch occurs once. This is the global IPC dispatch boundary, not complete handler-level authorization or consent proof.
- Public PR #592 latest exact head `a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133`: nine hosted workflows completed, eight successful and unsigned preview installer skipped by design. It covers metadata-only receipt inputs and source-order regression guards for receipt reservation, history/cache deletion and cloud dispatch. No installed-device or alternate invocation-path verification is claimed.
- Closed Public PR #546 unmerged as superseded by fresh-main PR #593; #593 is the sole active folder-import capability-snapshot optimization candidate. #593 remains draft; exact-head workflows for its latest correction commit `a4ca2fa50e2405115067b0dd18ad98e44df704d2` were not visible at refresh, so no pass is claimed.
- Closed Enterprise PR #439 unmerged as superseded by canonical evidence-manifest PR #452. Both changed the same readiness-manifest files; #452 carries the consolidated schema/freshness/provenance checks and explicit additional controls. Enterprise #440 remains open because its separate identity/key-custody/audit/rollback regression evidence is not being discarded as a duplicate.
- #120 remains open. Still required: complete command-to-capability/scope/consent/receipt matrix; handler-level negative tests for missing/stale capabilities, malformed scope, cancellation and policy-store failures before side effects; alternate Tauri invocation-surface review; model-download/update receipt coverage; and CI enforcement for new sensitive commands. Classification tests and source-order guards are not runtime authorization proof.
- No PR was merged; no production readiness, installed-device verification, release, remote execution or Collective Defence activation is claimed.


## 20.51 — Tighten source-order regression command boundaries — 7 December 2026

- Review of Public PR #592 found a false-confidence defect in the newly added history/cache source-order tests: the command-body helper searched for the literal backslash-n sequence before the next `#[tauri::command]`, not the actual newline. The extracted source region could extend to end-of-file, allowing later handlers to satisfy an assertion intended for the current handler.
- Corrected the history helper in commit `3060e3861fd193e899d410ab06ca3a384a94ec89` and the cache helper in `041fdf3749bdb0fba5430bb71bcb6e2fdab921fa`. Verified the branch text now contains actual newline escape literals for all relevant command-boundary searches; no runtime behavior changed.
- Exact-head workflows for #592 head `041fdf3749bdb0fba5430bb71bcb6e2fdab921fa` were queued at refresh (nine workflows; unsigned preview installers skipped by design). Do not transfer the predecessor head's eight successful workflows; await the exact-head result.
- This correction strengthens source-order regression isolation, but it does not provide runtime Tauri invocation coverage, complete command-by-command authorization, physical-device validation or closure of #120.


## 20.52 — Public #594 regression repair, #120 ownership reconciliation and Enterprise inventory freshness guard — 7 December 2026

### Public AI — history worker and regression repair
- PR #594 latest head: `f57495c3a8499e10ea28d21150e6a2b39643bf47`.
- The history listing operation now runs SQLite, credential-vault access, bounded legacy migration and retention cleanup through Tauri's blocking worker pool. The source-order guard was updated to inspect both the async command boundary and worker receipt ordering.
- Exact-head CI on predecessor `4664ecf0bd1ef7af3580d04b0a2aa883fa6c8df8` failed one Rust core parser unit test: `test_history_listing_maintenance_is_receipt_wrapped`. The test fixture still described the old synchronous command, so the updated guard correctly rejected it. Rust lint, Linux/macOS/Windows native tests, Android compatibility, SBOM, installer-size audit, CodeQL and IPC parity passed on that predecessor; these results are not transferred to the new head.
- Updated the test fixture in `scripts/test_native_command_security_map.py` to model the async command, blocking worker and a negative inline-execution case. No runtime security assertion was removed. Exact-head IPC parity and security-change watch passed on `f57495c3...`; Rust CI, CodeQL, SBOM, Android and installer audit were still running at this register refresh. Keep #594 draft until all exact-head required checks complete.

### Public AI — issue #120 and deduplication
- #120 remains open. The command inventory has 45 default registered commands plus seven opt-in peer-preview commands. The current inventory/security map is an audit scaffold, not proof of handler authorization.
- Reuse existing owners: #591 owns global trusted-window/origin and command dispatch denial-before-handler regressions; #592 owns selected-folder receipt metadata and persistent-state receipt ordering; #593 owns bounded capability-snapshot reuse for folder import; #590 owns fail-closed PDF capability reporting. Do not create parallel implementations for these same slices.
- The folder-import path already has tests for missing/unknown capability, cancellation, failed fresh capability lookup, post-picker capability loss, malformed selection and no traversal on denial. These guards are command-flow-specific but do not complete the full #120 matrix.
- Remaining #120 requirements: per-command trusted capability/scope/consent mapping; alternate invocation-surface audit; runtime/helper-level denial-before-side-effect coverage for every sensitive handler; model-download/update receipt policy; policy-store failure and stale-scope coverage; and a CI gate tying new sensitive commands to explicit policy mappings and tests. Keep model pulls fail-closed while provenance/store-size verification is unavailable.
- Deduplication decision: retain #591/#592/#593/#590 as distinct scopes; no duplicate branch or PR opened. #120 stays open as the umbrella acceptance issue.

### Enterprise AI — inventory freshness policy
- PR #453 head `079e20390ce6fdff13770b81bd45edd4445fc5ec` adds a fail-closed ceiling so callers can tighten but cannot widen the 15-minute model/runtime inventory evidence freshness policy. It includes exact-boundary and attempted-policy-widening unit tests.
- Exact-head hosted checks all passed: Enterprise CI (including Linux/macOS/Windows policy tests and PostgreSQL 16/17 tenant-isolation jobs), CodeQL, SBOM, Rust dependency security audit, customer-hosted control-plane HTTP adapter workflow and security-sensitive change watch.
- PR #453 remains draft and unmerged pending review. Hosted checks do not prove production identity, key custody, external anchoring or deployed customer service.

### Coordination and status discipline
- No default branch changed; no PR merged or closed; no release published; remote execution remains disabled.
- Implementation, unit/hosted CI and integration/device verification remain separate. No local Cargo execution or physical-device verification is claimed.


## 20.53 — Public #120 dedicated folder-import operation and current regression status — 7 December 2026

### Public AI — issue #120 implementation
- Extended the existing folder-import owner PR #593 rather than creating a parallel branch. Latest implementation head: `ec1b56cfb780e4f809b07d7804f3b17dbac8a7e6`.
- Replaced the misleading reuse of `file.analyze_text` (caller-supplied text analysis) with a dedicated trusted local operation `file.import.selected` for the native selected-folder import route.
- The new operation requires the registered CPU capability, at least 128 MiB available memory, a 60-second policy budget and a local Fortress/Smart plan. Optional model summarization remains separately gated by `document.summarize`.
- Both pre-picker and post-picker read-preflight paths use the dedicated operation. Existing cancellation, native-picker scope, bounded traversal, no-follow and receipt privacy behavior are preserved.
- Added planner coverage for the dedicated operation, missing CPU, insufficient memory and non-local mode; strengthened the static IPC security checker and its negative fixture so replacing the dedicated operation with `file.analyze_text` fails. Updated the sensitive-receipt checker and machine-readable security map.
- This closes one command-to-capability mapping slice only. It does not close #120's full handler authorization, alternate invocation, policy-store failure, stale scope or all-command denial matrix.

### Public AI — regression and deduplication
- PR #594 latest head: `f57495c3a8499e10ea28d21150e6a2b39643bf47`. Its exact-head Rust core tests passed after the history-worker test fixture was updated; IPC parity and security-sensitive change watch passed. Rust lint, Linux/macOS/Windows native tests, dependency audit, CodeQL, SBOM, Android and installer-size audit were still in progress at latest refresh. No all-green claim.
- PR #593 latest head `ec1b56cf...` triggered fresh exact-head workflows; at refresh they were queued/pending. Do not transfer any predecessor check results.
- PR #592 remains the receipt-metadata owner; #591 remains the global IPC denial-before-dispatch owner; #590 remains the PDF fail-closed capability owner. These scopes remain distinct. No duplicate implementation or superseded PR was opened.
- PR #546 remains superseded by #593; it must not be merged independently.

### Enterprise AI — independent verification
- PR #453 exact head `079e20390ce6fdff13770b81bd45edd4445fc5ec` completed all six hosted workflows successfully: Enterprise CI (Linux/macOS/Windows policy tests and PostgreSQL 16/17 isolation), CodeQL, SBOM, Rust dependency security audit, customer-hosted control-plane HTTP adapter and security-sensitive change watch.
- PR #453 remains draft and unmerged. The active tenant transaction work in #451 remains its own owner; no duplicate transaction abstraction was created.

### Release and verification boundary
- No default branch changed, no PR merged or closed, and no release published.
- No local Cargo run, physical-device validation, production identity/key-custody deployment or live remote execution is claimed.


## 20.54 — Exact-head CI refresh after Public regression and policy-mapping changes — 7 December 2026

- Public PR #594 head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: Rust core tests, Rust lint, frontend dependency audit, React TypeScript build and workflow lint passed. Linux/macOS/Windows native tests and Rust dependency audit were still in progress at the latest refresh. The corrected-head IPC parity and security-sensitive change watch passed. Do not mark the PR all-green until CodeQL, SBOM, Android, installer-size and all applicable native checks are complete.
- Public PR #593 head `ec1b56cfb780e4f809b07d7804f3b17dbac8a7e6`: fresh CI was queued/pending across Rust core/lint, native platform tests, dependency audit, IPC parity, Android, CodeQL, SBOM, handle-race and installer checks. No result from the predecessor head is carried forward.
- Enterprise PR #453 head `079e20390ce6fdff13770b81bd45edd4445fc5ec`: all six hosted workflows remain successful, including the complete cross-platform policy and PostgreSQL 16/17 tenant-isolation matrix. PR remains draft/unmerged.
- No main-branch change, merge, release, remote execution or physical-device verification occurred.


## 20.55 — Parallel regression hardening and exact-head failure correction — 7 December 2026

### Public AI — #120 / folder-import regression
- Extended the existing PR #593 branch only; no duplicate folder-import PR was created.
- Exact-head CI on predecessor `ec1b56cfb780e4f809b07d7804f3b17dbac8a7e6` found two Python source-guard fixture failures. Both fixtures called `require_local_operation()` without the now-required `file.import.selected` operation identifier, so the checker correctly rejected them before the webview-path assertion could run.
- Corrected the two fixture call sites in `scripts/test_native_command_security_map.py` to model the actual operation ID and resource plan. Commit: `80acbbfd4f7a67bb081e5551088e005f85212622`. This is test-fixture alignment only; no runtime authorization assertion was weakened or removed. New exact-head CI is required.
- #120 remains open. This does not complete alternate invocation-surface coverage or the full per-command consent/capability/receipt matrix.

### Enterprise AI — customer-lab evidence verifier
- Extended the existing readiness-manifest owner PR #452, not a second readiness gate.
- Added a regression asserting that a truthy non-boolean verifier result (for example the string `"verified"`) is rejected. The operational evidence gate requires the verifier to return the literal boolean `True`; false, exceptions and absent verifiers already fail closed.
- Commit: `a9d5d3a36e42244adf6879b6659dfe323474adc8` on `feat/canonical-customer-lab-evidence-20261207`. Exact-head CI is required; this is a test-only hardening change and does not provide a production artifact verifier or customer evidence.

### Cross-repository verification and ownership
- Public #594 exact-head CI on `f57495c3a8499e10ea28d21150e6a2b39643bf47` is green for the observed workflow set; unsigned preview installers were skipped by design. PR #593 predecessor had a CI failure isolated to the two stale fixtures above; its corrected head must be validated independently.
- Enterprise #453 remains the freshness-policy owner; #451 remains the tenant-transaction owner; #452 remains the customer-lab evidence-manifest owner. No duplicate implementation or branch was created.
- No default branch changes, merges, releases, production deployment or device verification are claimed.


## 20.56 — Parallel IPC classification and evidence-verifier regression hardening — 7 December 2026

### Public AI — #120 / scoped history read classification
- Extended existing PR #591, the global IPC command-policy owner; no duplicate IPC branch was created.
- Source review found `list_task_history` declared as `ScopedLocalRead` and also accidentally repeated in the `LocalMutation` match arm. Its dedicated regression already required `ScopedLocalRead`, while the duplicate arm contradicted that intent and could trigger an unreachable-pattern warning / fail policy expectations.
- Removed the duplicate `LocalMutation` entry. The command remains explicitly registered as a scoped read, alongside recent-search and receipt listings. Commit: `3263c3ab837089966cbd667b4cde42d350589c4d`.
- This is a classification correction only; history mutation commands remain LocalMutation. It does not complete handler-level capability/consent checks or the entire #120 matrix.

### Enterprise AI — customer-lab evidence verifier invocation boundary
- Extended existing PR #452, the canonical customer-lab manifest owner.
- Added a regression proving the injected artifact verifier is called exactly once for each required control after structural validation, and is not called at all when the manifest is malformed. This prevents invalid input from reaching the trusted verification boundary and pins verifier coverage for every required control.
- Commit: `b7a50342c9d1e3175695a44faa7ff8739cac1117`. Test-only; it does not implement a production artifact verifier, authenticate signatures or establish customer readiness.

### Coordination
- Public #591 and Enterprise #452 remain draft/unmerged. Exact-head CI is required for both new commits; predecessor checks are not transferred.
- No main-branch changes, merges, releases, production deployments or device verification are claimed.


## Parallel engineering refresh — 7 December 2026, latest exact-head evidence

### Public AI

- **PR #593 — selected-folder capability snapshot:** latest head `df9afd379fd535efee1a4c39c7073ca907de59d1`. Corrected the sensitive-command receipt checker to expect the actual `file.import.selected` operation rather than the stale `file.analyze_text` marker. Updated root and desktop Cargo lockfiles to `serde_json 1.0.157`, checksum `debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc`. Exact-head IPC parity, CodeQL, SBOM, Android compatibility and security watch passed at the latest poll; main CI, installer-size and handle-race workflows remained queued. Preview installers were skipped by design. Do not call fully CI-verified yet.
- **PR #591 — denial before peer-command dispatch / #120:** latest head `37aef1146c00bdc1a8a9c7e33f9645801eed0286`. Aligned the conflicting `list_task_history` policy tests and runtime classification: the command performs bounded legacy migration/retention cleanup, so it is classified as `LocalMutation`; pure recent-search and receipt listings remain `ScopedLocalRead`. Exact-head IPC parity, SBOM and security watch passed; CI, Android, CodeQL, installer-size and handle-race checks were pending/in progress. Keep #120 open; this resolves one classification conflict, not the full handler-by-handler authorization matrix.
- **PR #592 — receipt metadata:** exact head `041fdf3749bdb0fba5430bb71bcb6e2fdab921fa`. Rust CI, installer-size, IPC parity, handle-race, SBOM, CodeQL and security watch passed on the recorded run; Android build failed while Maven Central returned HTTP 429 for Kotlin 2.3.21 artifacts. Treat this as an external dependency-service throttle, not a source-code regression; rerun Android validation before merge.
- **PR #594 — history worker offload:** exact head `f57495c3a8499e10ea28d21150e6a2b39643bf47`. CI, Android, installer-size, IPC parity, handle-race, SBOM, CodeQL and security watch passed; unsigned preview installers were skipped. PR remains draft/unmerged pending review and integration ordering.
- Public remains local-first and independent of Enterprise. No new shared protocol, duplicate folder-import implementation, or runtime dependency was introduced.

### Enterprise AI

- **PR #455 — customer-selected OIDC membership resolver:** latest head `80c39d2d85737ba91ba9fcadc269411757a8fa4d`. Resolver migration is numbered 0024; CI and migration validator reference 0024; migration and test comments now agree. PostgreSQL fixture inserts bind `ujani.tenant_id` before each tenant's operator-subject changes, satisfying the existing authority trigger without weakening it. Root and `apps/control-plane/Cargo.lock` now pin patched `serde_json 1.0.157`. Fresh exact-head workflows were queued at the latest poll; no PostgreSQL-chain or RustSec pass is claimed yet.
- **PR #451 — async tenant transaction boundary:** latest head `ba9a9c41ab6b97f7fbd9bf628ae02a9869e00b79`. Applied the exact rustfmt correction found in the HTTP-adapter workflow and updated both root and control-plane lockfiles to `serde_json 1.0.157`. Fresh exact-head workflows were queued at the latest poll; no full CI pass is claimed.
- PRs #447 and #449 remain open and unmerged. Keep migration sequencing #447 (0022), #449 (0023), then #455 (0024), followed by complete PostgreSQL 16/17 validation. The resolver does not by itself implement a production OIDC verifier, production HTTP service or complete tenant-scoped PostgreSQL repository.
- The RustSec audit also reports three allowed unmaintained-crate warnings for `zbus_names`, `zvariant` and `zvariant_derive`; no fixed upgrade was available in the recorded audit. Keep these visible; do not suppress them as if they were patched.

### Verification and merge discipline

- No PR was merged and no release/deployment/device test is claimed.
- Only exact-head passing checks are counted. Pending workflows and predecessor-head results do not validate newer commits.
- No local Cargo/PostgreSQL execution, customer OIDC provider, customer credentials or physical endpoint environment was available in this repository-only pass.
- Next: verify new exact-head CI for #593/#591 and #455/#451; rerun #592 Android after the Maven 429; then integrate compatible green work and continue #120 plus Enterprise service composition.


## Daily execution refresh — 8 December 2026 (IST)

Evidence source: live GitHub PR heads and workflow/job logs inspected during this run. This is an update to the existing register, not a new backlog or release declaration.

### Public AI — exact-head findings and corrections

- Default branch remains `main` at `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- PR #591 head `37aef1146c00bdc1a8a9c7e33f9645801eed0286` had a real Rust-core CI failure: the static high-risk IPC classification fixture still expected `list_task_history = ScopedLocalRead`, while the implementation correctly classifies it as `LocalMutation` because bounded legacy migration/retention can write. Updated the test expectation and explanatory comment; correction commit `6da017c7f62bee0c868a1cfd83b14498b89f5e0b`. New exact-head CI is required; predecessor failure is retained as evidence.
- PR #593 head `df9afd379fd535efee1a4c39c7073ca907de59d1`: Rust/core CI, CodeQL, SBOM, Android, IPC parity and security watch passed. Installer-size and filesystem handle-race workflows were marked failed because the macOS jobs were cancelled; Linux and Windows jobs passed. Do not classify these as completed cross-platform passes. Re-run cancelled macOS jobs and verify the exact head.
- PR #594 head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: CI, IPC parity, CodeQL, SBOM, Android, installer-size and security watch passed; unsigned preview installers were skipped by design. Do not infer a physical-device pass.
- PR #590 head `f3534c3fa22530c4b5765d5b2eeae14631624a73`: CI, IPC parity, CodeQL, SBOM, Android, installer-size and security watch passed. PDF remains fail-closed on platforms without verified isolation.
- Issue #120 remains open. The above classification correction does not complete per-command capability/consent/receipt verification.

### Enterprise AI — exact-head findings and corrections

- Default branch remains `main` at `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- PR #457 head `7bfc3679c133e04b3ea1cea1e224982ad4dc8a92` had two concrete CI defects: (1) validator attempted to load the Public local-only v2 reference vector, but the file was absent from the Enterprise repository; (2) root and control-plane lockfiles still pinned vulnerable `serde_json 1.0.154` after RustSec advisories RUSTSEC-2026-0650 and RUSTSEC-2026-0649 (patched in 1.0.157). Added the exact Public reference vector and updated both lockfiles to 1.0.157, matching the already-reviewed lockfile-only delta in PR #451. Commits: fixture `bc906cf1fa3bb9eccc7698b2952fd2b4cd83e2e1`; root lock `0e125037bb14c8ae12edc5d9a0cc77d8aed0bf49`; control-plane lock `960c390c82ba6c7c3383072b0f197e6a2b140802`. New exact-head CI/RustSec is required; old failures remain in history.
- On the failing #457 head, PostgreSQL 16/17 tenant-isolation checks, CodeQL, SBOM and security watch passed. Linux/Windows policy checks failed on the missing fixture; macOS was cancelled. RustSec reported the two fixable serde_json vulnerabilities and three allowed unmaintained warnings for zbus_names, zvariant and zvariant_derive. The new lockfiles address only the two serde_json advisories; the three warnings remain visible pending a maintained keyring dependency path.
- PR #451 head `ba9a9c41ab6b97f7fbd9bf628ae02a9869e00b79`: six recorded workflows passed, including PostgreSQL 16/17, HTTP adapter, RustSec, CodeQL, SBOM and security watch. This verifies transaction-contract tests, not a live production PostgreSQL adapter/service.
- PR #455 head `80c39d2d85737ba91ba9fcadc269411757a8fa4d`: core/adapter/RustSec/CodeQL workflows were cancelled in the returned run set; do not claim complete validation.
- Issue #90 remains the P0 service-composition owner; PR #451 is a transaction contract, not a deployed service. Remote execution remains disabled.

### Shared ordered next work

1. Re-run exact-head Public #591 and Enterprise #457 after the above corrections; require Linux, Windows and macOS checks where available.
2. Retry the cancelled macOS jobs for Public #593 and inspect any true failure separately from cancellation.
3. Continue Public #120 with the next unowned command-level authorization/denial-before-side-effect slice; do not duplicate the global dispatch gate or metadata-only receipt helper.
4. Continue Enterprise #90 with the next safe service-composition slice; retain customer-controlled OIDC, database, key custody and anchor configuration as explicit deployment dependencies.
5. Keep all PRs unmerged until exact-head checks, reviews and required protections are satisfied. No release, deployment, device verification or remote execution is claimed.


### 8 December follow-up — Public IPC test coverage and exact-head queue

- Extended the existing PR #591 policy-classification fixture to explicitly require `list_recent_local_searches` and `list_execution_receipts` to remain `ScopedLocalRead`, matching the current policy implementation and preventing future reclassification as generic metadata reads.
- Commit: `8cc03fdb41277c4d0ad3e8e69f0953b90e7a96a2`; current PR #591 head is this SHA.
- Exact-head workflows at latest poll: IPC manifest parity queued; CI pending; installer-size pending; SBOM in progress; Android, handle-race, CodeQL and security watch queued. Unsigned preview installer skipped by design. No exact-head green claim.
- The prior #593 macOS handle-race and installer-size jobs were retried; both workflows are queued again. Linux/Windows succeeded on the prior run; retry results remain pending.


## 8 December exact-head CI refresh

Live GitHub workflow query confirms these Public PR-head checks completed successfully:

- PR #591 head `8cc03fdb41277c4d0ad3e8e69f0953b90e7a96a2`: UJANI CI, IPC manifest parity, filesystem handle-race regression, CodeQL, SBOM, Android compatibility, installer-size audit and security-sensitive change watch all succeeded. Unsigned preview installer workflow skipped by design.
- PR #593 head `df9afd379fd535efee1a4c39c7073ca907de59d1`: same eight applicable workflows succeeded, including retried filesystem handle-race and installer-size workflows. This resolves the earlier cancelled-job uncertainty at workflow level; it does not equal physical-device verification.
- PR #594 head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: all eight recorded workflows succeeded except unsigned preview installers, skipped by design.

These are exact-head hosted CI results. Installed-package UI/PDF/device testing, production signing and complete release-gate evidence remain outstanding. PRs remain draft/unmerged; no release-ready claim.


## 8 December 2026 — exact-head refresh and follow-up

- Public PR #591 head `8cc03fdb41277c4d0ad3e8e69f0953b90e7a96a2`: all eight applicable workflows succeeded — UJANI CI, IPC manifest parity, filesystem handle-race, CodeQL, SBOM, Android compatibility, installer-size and security-sensitive change watch. Unsigned preview installer skipped by policy. The dispatch guard still does not close issue #120's handler-specific consent/capability/receipt matrix.
- Public PR #592 head `041fdf3749bdb0fba5430bb71bcb6e2fdab921fa`: CI, CodeQL, SBOM, IPC parity, filesystem handle-race and installer-size passed. Android arm64 native compilation passed, but unsigned debug APK assembly failed because Maven Central returned HTTP 429 while Gradle resolved Kotlin build dependencies. This is an external rate-limit failure, not a Rust compile or application-code failure. Failed Android job was re-run; its new attempt is queued and must be checked before claiming green.
- PR #592 reduces selected-folder and document-operation receipt inputs to operational metadata (mode/model/count/byte lengths/language); filenames and document bytes/content hashes are excluded. Unit regressions assert equal-shape private inputs produce identical receipt fields. This is a privacy hardening slice, not full receipt coverage or tamper-proof audit.
- Issue #120 remains open. Runtime authorization for every sensitive handler, native confirmation semantics, path scope, policy-store failure behavior, and alternate invocation paths remain to be completed and reviewed.
- No Public PR merged; main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`. Installed-package UI/PDF tests, physical device validation and release signing remain outstanding.


### 8 December follow-up — model-download ordering guard

- Extended Public PR #592 on the existing receipt/privacy branch with commit `0e4edc4ff18727c4e7ab8ae26a38a06c4d3af658`.
- `scripts/check_sensitive_command_receipts.py` now enforces the source order for `pull_ollama_model`: verified-download preflight and mode/model validation, task registration, native consent, cancellation check, durable receipt reservation, Ollama pull, and outcome receipt. This closes one concrete regression-detection gap under issue #120 without duplicating the global IPC dispatch gate in #591.
- Current PR #592 head is `0e4edc4ff18727c4e7ab8ae26a38a06c4d3af658`; exact-head CI has been created and is queued/in progress. No result is carried forward from the previous head.
- The previous-head Android retry is still in progress. Its initial failure was Maven Central HTTP 429 during Gradle dependency resolution; native Rust compilation had succeeded. No APK build success is claimed until retry completion.


### 8 December exact-head dependency reconciliation — Public #592

- RustSec on the prior Public #592 head `0e4edc4ff18727c4e7ab8ae26a38a06c4d3af658` found two real advisories in `serde_json 1.0.154`: RUSTSEC-2026-0649 and RUSTSEC-2026-0650. Both specify `1.0.157` as patched.
- Reused the same minimal, previously validated lockfile patch already present in Public #591. PR #592 root lockfile commit: `66f8a7958045b20f40f0e35a8eba064585e6dbaf`; desktop lockfile commit: `8300e81c4f70f30cca8cbc631e04f2e313904ce4`. Both lockfiles now resolve `serde_json 1.0.157`; this is a dependency remediation change, not a code advisory suppression.
- Current PR #592 head: `8300e81c4f70f30cca8cbc631e04f2e313904ce4`. Fresh exact-head checks are queued/in progress, including RustSec, native platform tests, Android arm64 compatibility, CodeQL, SBOM and installer builds. Do not count the predecessor RustSec failure or predecessor CI successes as current-head results.
- The prior Android retry was superseded/cancelled by the newer commit. Android arm64 compatibility is queued on the current head; no APK success is claimed yet.


### Current exact-head CI snapshot — Public #592

- At head `8300e81c4f70f30cca8cbc631e04f2e313904ce4`: React TypeScript build, frontend dependency audit and IPC policy/manifest parity are successful. Android arm64, native platform tests, RustSec, Rust lint, installers, SBOM and other platform checks are still queued/in progress. The current-head RustSec job has not yet reported a result after the lockfile update to `serde_json 1.0.157`.
- No full green claim; do not merge or treat the earlier-head Android 429/RustSec failures as resolved until current-head checks complete.


### 8 December follow-on P0/P1 work — Public #592 current head

- Added a fail-closed document-workflow graph-order guard in commit `2980b4ffefc9f8f0419690a435d9542fcee19077`. The sensitive-command CI checker now requires the workflow plan rejection branch (`if !plan.accepted` and its preflight rejection) before constructing receipt inputs. This is a source-order regression guard, not proof of runtime capability enforcement on every alternate invocation path.
- Current PR #592 head is `2980b4ffefc9f8f0419690a435d9542fcee19077`. Exact-head CI has restarted. At first poll, React TypeScript, workflow lint, frontend dependency audit, IPC parity and security-sensitive change watch passed; Rust/native tests, Android, RustSec, lint, SBOM, handle-race and installers were queued/in progress. No full current-head green claim.
- Predecessor head `8300e81c4f70f30cca8cbc631e04f2e313904ce4` had all code/security/platform tests passing except installer-size audit still in progress at last observation; do not carry those results to the new head.


### 8 December command audit documentation update — Public #592

- Added a source-reviewed per-command audit slice for `execute_document_workflow` and `pull_ollama_model` to `docs/NATIVE-COMMAND-AUDIT-INVENTORY.md` in commit `4bb7e8ef43e277d0003ca8b5bda2541200bfff56`.
- The table records caller, capability, input/scope, side effects, consent, cancellation/bounds, fail-closed behavior, receipt privacy and automated regressions. It explicitly states that UJANI-managed model download remains disabled at the verified-artifact preflight until artifact provenance/licence/size and Ollama daemon store path/free-space are independently verifiable.
- Current PR #592 head is `4bb7e8ef43e277d0003ca8b5bda2541200bfff56`. Exact-head workflows have restarted; at first poll SBOM and handle-race jobs had started while most checks were queued. No current-head green claim.
- Issue #120 remains open: this slice documents two handlers and strengthens the graph-rejection source-order guard, but does not complete all 45 default plus 7 peer-preview command audits, runtime forged-IPC/alternate-entry tests or platform consent-dialog validation.


### Latest Public #592 current-head check snapshot — 8 December

- Current PR head `4bb7e8ef43e277d0003ca8b5bda2541200bfff56` includes the new per-command audit documentation and prior graph-rejection source-order guard.
- At latest poll: React TypeScript build, workflow lint, SBOM and Linux handle-race passed; Windows/macOS native and handle-race, Rust core, Rust lint, Android, RustSec, installer builds, CodeQL, IPC parity and security watch were still queued/in progress. The unsigned preview installer is skipped by design.
- This head has no complete green evidence yet. Earlier-head checks are not substituted for this SHA.


### Final poll for this work session — Public #592 head `4bb7e8ef43e277d0003ca8b5bda2541200bfff56`

- Passed: frontend dependency audit, React TypeScript build, GitHub Actions workflow lint, IPC policy/manifest parity, SBOM, security-sensitive change watch and Ubuntu filesystem handle-race.
- Still pending/in progress: Windows/macOS/Linux native tests, Windows/macOS handle-race, Rust core tests, Rust lint, RustSec, Android arm64, CodeQL/analysis, three platform installers and installer-size checks. Unsigned preview installer is skipped by design.
- No failed checks observed at this poll; no complete exact-head green claim. All P0/P1 merge/release decisions remain gated on the remaining jobs and independent review.


### 8 December 2026 — Public #120 follow-up on document receipt ordering

- Public PR #592 now adds an exact-order source guard requiring metadata-only `local_document_receipt_context` after the local capability authorization and before managed dispatch for selected text summary, selected document, PDF extraction/summarisation and local translation. PDF receipt creation is required after bounded decode and before managed processing. The helper accepts only operation/model/mode, byte length and language; it does not accept filenames or document bytes.
- Implementation commit: `2a9a2914fc62cbe8724c7f67e35fcafad6557512` (guard); inventory note commit: `744bcf1e9bd1716c575c4b7939f52143257c23b3`. Current PR #592 head: `744bcf1e9bd1716c575c4b7939f52143257c23b3`.
- Exact-head CI snapshot at this update: security-sensitive change watch passed; filesystem handle-race, CodeQL and SBOM in progress; main CI and Android pending; installer-size and IPC parity queued; unsigned preview installer skipped by design. No all-green claim.
- Issue #120 remains open. This guard is source-level regression coverage only; it does not replace runtime forged-IPC/alternate-entry tests, per-command denial-before-side-effect tests or OS consent-dialog/device validation.


### Public #592 latest head — 8 December 2026

- Latest source/inventory head: `4515d0a8bd7270a8d50397bf471d0ad379fcb2c4`. It includes the document/PDF/translation receipt-order guard and the `history::list_task_history` maintenance-before/after-receipt ordering guard.
- The new head's workflow runs were not yet returned by GitHub at the last refresh. Do not carry forward earlier-head green checks; no CI pass is claimed for this SHA yet.
- #120 remains open for full command matrix coverage, runtime forged-IPC/alternate-entry negative tests, receipt crash-atomicity assessment and OS consent/device validation.


### Public #592 exact-head CI refresh — 8 December 2026

- At latest refresh for `4515d0a8bd7270a8d50397bf471d0ad379fcb2c4`: IPC policy/manifest parity passed; handle-race, installer-size, security watch, CodeQL, main CI, SBOM and Android workflows were queued/pending; unsigned preview installer skipped by design. No failures were reported, but no full-green claim.


### Integration review and regression correction — Public #592, 8 December 2026

- Reviewed the complete #592 patch across folder import, history, document/PDF/translation receipts, cloud transfer preflight, source-order guards and lockfiles.
- Found and corrected a weakness in the new cloud-dispatch source-boundary Rust test: it searched for the literal backslash+n sequence rather than the newline preceding the next Tauri command, so its extracted command range could include later functions. Commit `7910762a5c1dabc3f5d1a6d161e885981a36005a` changes this to a bounded newline search and fails explicitly if the next command boundary is absent.
- Current exact-head workflows for `7910762a5c1dabc3f5d1a6d161e885981a36005a`: security-sensitive change watch passed; SBOM and filesystem handle-race/Android checks in progress; IPC parity, CodeQL, main CI and installer-size queued. Unsigned preview installer skipped by design. No failures reported; no all-green claim.
- Integration review also confirms the receipt helper reserves capacity before invoking the mutation closure and persists a metadata-only completed/failed outcome. Receipt persistence failure after a committed state mutation is surfaced to the caller and queued for retry when possible; this recovery behavior still needs real storage/device testing.



### Public cancellation IPC hardening — 8 December 2026

- Added `acknowledge_accepted_cancellation` around the `cancel_active_task` progress event. The acknowledgement closure is invoked only when `request_task_cancellation` accepts the request.
- Rust regressions verify rejected/unknown IDs emit zero acknowledgements and accepted cancellation emits exactly one. This prevents false-positive UI feedback; it does not prove renderer authorization or OS-level cancellation.
- Source commit: `bc7d129a2ea17466aec894d9f9d9d0ed1e468bff`. Audit inventory update: `cafe0f72155c90e3f5cf4b99012ef1988de14c33`. Latest #592 head is the inventory commit.
- Exact-head workflows on `cafe0f72155c90e3f5cf4b99012ef1988de14c33`: security watch and IPC manifest parity passed; Android, CodeQL, main CI, SBOM, handle-race and installer-size workflows were in progress at the last refresh. Unsigned preview installer skipped by design. No all-green claim.
- Issue #120 remains open for the complete command-by-command authorization matrix, runtime forged-IPC/alternate-entry coverage, receipt crash atomicity and OS/device validation.


### 20.57 — Ollama model-pull progress parser regression coverage — 8 December 2026

- Public PR [#595](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/595), branch `test/ollama-pull-progress-bounds-20261208`, adds three focused tests in `apps/desktop/src-tauri/src/ollama.rs`.
- Tests cover hostile completed/total counters (progress remains below 100% until explicit success), status/error text control-character stripping and byte bounds, malformed JSON, and non-numeric/negative counters.
- Latest implementation commit: `1d3cd1edc5c7abc18ab622ff4551082baa1fb9bb`.
- This is test hardening of existing behavior, not a new runtime feature. No local Cargo tests or builds were run in this session. Exact-head hosted CI is required.
- It does not complete #120's command-level authorization/receipt review for model pulls, nor prove installed-device download behavior. Keep #120 open.
- Status: Implemented (test code); Unit-tested: not run locally; CI-verified: pending exact head; Integration/device/release verification: not done.


### 20.58 — Public model-pull regression correction and dependency update — 8 December 2026

- Public PR [#595](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/595) initially failed exact-head CI at SHA 1d3cd1edc5c7abc18ab622ff4551082baa1fb9bb.
- Root cause: four invalid Rust Unicode escape sequences in the newly added tests (\\u0001 / \\u0007). This caused the Rust compile failure and cascading Android, platform-native and installer-sidecar failures; it was not evidence of three independent platform defects.
- Corrected the source to valid Rust escapes in commit 7bdff6c7fca8b4271f40cd7b26add0eff06c7b4f.
- Updated both Cargo.lock and apps/desktop/src-tauri/Cargo.lock to serde_json 1.0.157, using the crates.io checksum already present in Enterprise PR #455, commits 523227afc75d0a36038916234982a60bed7a0f02 and 71a7baa54dbb832d66d557be3a5928460e19c6d2.
- Latest Public PR head at register refresh: 71a7baa54dbb832d66d557be3a5928460e19c6d2. GitHub had not yet returned exact-head PR workflow runs at first refresh. Do not carry forward earlier CI failures or passes; latest-head verification remains pending.
- No local Cargo command was run. The lockfile patch is awaiting --locked build and RustSec CI verification. This does not remediate the other older advisories tracked in issue #542.
- Status: source/lockfile changes committed; unit tests not run locally; exact-head CI pending; integration/device/release verification not done.

### 20.59 — Enterprise OIDC membership resolver byte-bound correction — 8 December 2026

- Enterprise PR [#455](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/455) originally used PostgreSQL length(text) for a documented 512-byte issuer and subject limit. PostgreSQL counts characters, so multi-byte UTF-8 values could exceed the intended byte bound.
- Replaced both checks with octet_length(...) in migration 0024, commit d22e7a15aa7cce1e61575b1e148a60514512cd14.
- Added negative SQL cases for multi-byte issuer and subject values exceeding 512 bytes, commit c505188f46d77cdd3cbcbba5b076b9926efa5de5.
- Extended the static migration validator to require both byte-count checks, commit d46df46160f211b84ea6669cd2730b5fdc1a4f00.
- Exact latest PR head: d46df46160f211b84ea6669cd2730b5fdc1a4f00. Latest-head Enterprise CI, RustSec, CodeQL, SBOM and PostgreSQL tests are pending/running; earlier-head passes are not carried forward.
- This strengthens the database membership resolver only. It does not implement OIDC discovery/JWKS verification, callback/state/nonce/PKCE handling, a concrete PostgreSQL runtime repository or a deployable customer-hosted login service.
- Status: implementation and regression code committed; database/CI verification pending; customer IdP and live service integration not verified.


### 20.60 — Exact-head CI and RustSec refresh for Public PR #595 — 8 December 2026

- Exact PR head: 71a7baa54dbb832d66d557be3a5928460e19c6d2.
- Completed successfully: GitHub Actions workflow lint, Rust lint, frontend dependency audit, React TypeScript build, Rust core tests, Rust dependency security audit, Ubuntu filesystem handle-race, JavaScript/TypeScript CodeQL, SBOM and security-sensitive change watch.
- Still running at refresh: Tauri native tests on Linux/Windows/macOS, Android ARM64 compile, Windows/macOS handle-race, Windows/macOS/Linux installer size audits and Rust CodeQL.
- Unsigned preview installer workflow skipped by design. No failures were reported on this corrected head at the refresh. This is partial exact-head CI, not an all-green result.
- The RustSec audit no longer reports RUSTSEC-2026-0649 or RUSTSEC-2026-0650 after the serde_json 1.0.157 lockfile update. It still reports seven older allowed warnings tracked in issue #542: chrono, proc-macro-error, ttf-parser, zbus_names, zvariant, zvariant_derive and glib. The audit workflow's success must not be described as a clean dependency graph.
- The target desktop lockfile contains pin-project-lite 0.2.19 from merged PR #530. A cargo-audit tool installation warning referenced 0.2.17; the repository's desktop lockfile validation confirms the prior 0.2.18 is absent.
- Status: source and lockfile changes committed; hosted checks partly passed; platform/integration/device/release verification remains pending.


### 20.61 — Public IPC minimum-risk classification guard — 8 December 2026

- Extended the existing IPC policy/registration/manifest parity checker with explicit semantic minimum classifications for sensitive commands.
- Cloud AI dispatch and Ollama model pull must remain ExternalTransfer; local search and execution-receipt listing must remain ScopedLocalRead; document/folder/history state-changing commands must remain LocalMutation.
- Added duplicate-classification detection and focused regression tests.
- Commits on PR #591: d419e45e08b18432bd5ffbfc4a124e60b962b262, 537e53b398ac0598e7f8c51b592a51cdb15141c6, d15fa5da4dc25feccb31bb74d3b86666b219f93f.
- Exact-head PR #591 CI was triggered after these commits and was pending at register refresh. No local Python execution was available. This is a semantic inventory guard only; it does not replace handler-level capability/consent/scope checks or denial-before-side-effect tests.
- PR #591 remains draft. No merge or production verification.

### 20.62 — Public CI refresh across active P0 work — 8 December 2026

- PR #595 head 71a7baa54dbb832d66d557be3a5928460e19c6d2: all reported hosted workflows completed successfully (CI, Android compatibility, CodeQL, SBOM, installer size, filesystem race and security change watch); unsigned preview installer skipped by design. RustSec audit no longer reports the two serde_json advisories, but seven older allowed warnings remain.
- PR #592 head cafe0f72155c90e3f5cf4b99012ef1988de14c33: all reported hosted workflows passed, unsigned preview installer skipped.
- PR #594 head f57495c3a8499e10ea28d21150e6a2b39643bf47: all reported hosted workflows passed, unsigned preview installer skipped.
- PR #590 head f3534c3fa22530c4b5765d5b2eeae14631624a73: all reported hosted workflows passed, unsigned preview installer skipped. This deliberately reports PDF extraction unavailable on Windows/macOS/Android and Unknown on Linux pending device-level isolation verification; it does not prove isolation.
- PR #591 prior head 8cc03fdb41277c4d0ad3e8e69f0953b90e7a96a2 passed hosted CI, CodeQL, IPC manifest parity, filesystem race, installer size, SBOM and Android checks. New semantic classification guard commits changed the head to d15fa5da4dc25feccb31bb74d3b86666b219f93f; fresh exact-head checks are pending.
- PR #588 register-only head fef4e9304c9a197d409e87b68b947e2198453de7 had its CI workflow fail; investigate before treating the register PR as ready.


### 20.64 — Register PR CI failure triage — 8 December 2026

- Public PR #588 previous head fef4e9304c9a197d409e87b68b947e2198453de7 had RustSec failure in the locked workspace dependency audit (step: Audit locked workspace dependencies). React/TypeScript, frontend audit, Rust lint, Rust core tests, Windows/macOS/Linux Tauri tests and workflow lint passed.
- The failure is the same serde_json 1.0.154 pair of advisories already remediated on Public PR #595. Do not duplicate lockfile edits into this documentation branch; keep #588 draft until #595's patched lockfiles land or the branch is cleanly rebased.
- New Public register head cd0290096fbc914324d3aca9419c92a444d23893 has queued CI/security-watch at refresh. Exact-head result pending.
- PR #591 latest head d15fa5da4dc25feccb31bb74d3b86666b219f93f: semantic IPC classification guard's policy/manifest parity workflow passed; Android, filesystem race, CodeQL, SBOM and installer checks were in progress, and main UJANI CI was queued. No full pass yet.


### 20.66 — Public #591 parser regression correction — 8 December 2026

- Exact failing head: `d15fa5da4dc25feccb31bb74d3b86666b219f93f`. Hosted UJANI CI failed only in the Rust core job's Python IPC-policy parser tests: the synthetic fixture indented the next function declaration, while the parser required an unindented newline boundary. Other reported jobs on that head passed (Rust lint, frontend build/audit, workflow lint, macOS/Windows/Linux native tests, Rust dependency audit); the separate Android, CodeQL, SBOM, filesystem race, installer-size, IPC parity and security-watch workflows also passed.
- Corrected both policy parser boundary lookups to tolerate indentation without changing policy parsing or duplicate-classification rejection. Commit: `24629e1f2c9f59a628a5551cb1dae5f99fe0706b` on PR #591.
- On the corrected head, IPC policy/manifest parity and security-sensitive change watch passed; main CI, Android, CodeQL, SBOM, filesystem race and installer-size checks were in progress at the last refresh. Exact-head verification remains pending; predecessor results do not transfer.
- PR #591 remains draft. The parser remains an inventory/classification guard, not proof of all handler-specific authorization or consent checks. No merge or device verification.


### 20.67 — Registered cloud-transfer IPC denial regression — 8 December 2026

- Extended the existing Public PR #591 with a focused regression using the actual registered `execute_cloud_ai_task` command. When the renderer origin is untrusted, the registered dispatch helper returns `UntrustedWindowOrOrigin` and the handler closure is not invoked.
- Commit: `a804faccacb20a1f25955b7d989c9cc5e0ff6ec1`.
- Preceding exact head `24629e1f2c9f59a628a5551cb1dae5f99fe0706b` completed all nine reported workflows successfully (main CI, installer size, IPC policy parity, security watch, filesystem race, Android, SBOM and CodeQL; unsigned preview installers skipped by design).
- New exact head `a804faccacb20a1f25955b7d989c9cc5e0ff6ec1`: IPC parity and security watch passed; main CI queued, Android/CodeQL/SBOM/filesystem/installer checks in progress at refresh. Do not carry predecessor green checks forward.
- This tests the global untrusted-origin denial before dispatch. It does not complete handler-level capability, per-task consent, filesystem scope or receipt auditing in issue #120. PR #591 remains draft.


### 20.68 — Parallel-workstream evidence refresh — 8 December 2026

Default branches re-read for this run:
- Public main: `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- Enterprise main: `f008dbb45f2d0138cc64872cb883aac32b58fa71`.

Public exact-head evidence:
- PR #591 latest inspected head `8cc03fdb41277c4d0ad3e8e69f0953b90e7a96a2`: all nine reported workflows completed successfully (UJANI CI, Android compatibility, CodeQL, SBOM, installer-size, filesystem handle-race, IPC policy parity and security watch; unsigned preview installer intentionally skipped). This is CI evidence for policy classification/dispatch boundary tests, not completion of issue #120's handler-by-handler consent/capability/receipt matrix.
- PR #592 latest inspected head `cafe0f72155c90e3f5cf4b99012ef1988de14c33`: all nine reported workflows completed successfully, including Android, native handle-race, IPC parity, CodeQL, SBOM, installer-size and UJANI CI. Its receipt-reservation/source-order guards remain partial evidence; command-level runtime invocation and full #120 acceptance remain open.
- PR #595's earlier head `7bdff6c7fca8b4271f40cd7b26add0eff06c7b4f` had several workflows cancelled after a subsequent push; do not count cancelled workflows as passed. Re-read its current exact head before assigning status.
- PR #588 remains a draft register-only PR. This section records the above exact-head evidence and does not change runtime behavior.
- The earlier Android failure on PR #591 head `a804faccacb20a1f25955b7d989c9cc5e0ff6ec1` was a Maven Central HTTP 429 during Gradle Kotlin artifact resolution. It is superseded by the later successful Android workflow on `8cc03fdb...`; preserve the historical failure rather than calling it a source compile defect.

Enterprise cross-project evidence (see Enterprise register and PR #454): PR #451 transaction contract, #455 membership resolver and #457 inventory validator parity have hosted CI evidence on their recorded exact heads; these remain unmerged provider/validator foundations, not a production service or live inventory ingestion.

Still open: Public #120 and #70; Public RustSec issue #542 and major migration #173; Enterprise #90/#353, #356, #20 and #414. No remote execution, release readiness, physical-device verification or customer-hosted production integration is asserted.


### 20.69 — Android dependency retry and current Public P0 verification — 8 December 2026

- Inspected the failed Android arm64 job on PR #591 head `a804faccacb20a1f25955b7d989c9cc5e0ff6ec1`. Rust Android compilation succeeded; APK assembly failed while Gradle fetched Kotlin artifacts from Maven Central (HTTP 429 Too Many Requests). This was a transient dependency-rate-limit failure, not a Rust compile error.
- Re-ran the failed job and added a bounded three-attempt retry around APK assembly in `.github/workflows/android-native-check.yml`. Retries occur only for explicit transient network/dependency signatures (HTTP 429/5xx, connection reset, read timeout, DNS resolution failure); deterministic build failures still fail immediately. Commit: `9935a2c9741e99cde7c56eb679baf23a48fbade7` on existing PR #591.
- At refresh, the new #591 head had IPC parity and security watch passed; Android, main CI, CodeQL, filesystem race, SBOM and installer-size checks were still running. No all-green claim for this head.
- PR #595 head `71a7baa54dbb832d66d557be3a5928460e19c6d2` remained green across all eight reported workflows; preview installer intentionally skipped. PR #592 head `cafe0f72155c90e3f5cf4b99012ef1988de14c33` remained green across all nine reported workflows.
- Issue #120 remains open. The global IPC pre-dispatch trust gate and classification checks do not complete handler-specific capability, per-task consent, filesystem scope, cancellation and receipt coverage for every sensitive command. No claim of complete IPC authorization or runtime invocation testing.
- No merge or release is asserted. Android artifact signing and physical-device installation remain unverified.


### 20.70 — Public Android exact-head verification after retry guard — 8 December 2026

- PR #591 exact head `9935a2c9741e99cde7c56eb679baf23a48fbade7`: Android ARM64 native compatibility job completed successfully after the bounded APK-build retry wrapper was added. IPC policy/manifest parity, security-sensitive change watch and SBOM also passed.
- At refresh, the remaining exact-head workflows (UJANI CI, CodeQL and installer-size audit) were still running. The unsigned preview installer workflow was skipped by design. Do not report the head all-green until the three remaining workflows complete.
- The Android job succeeded on this run; logs did not show a transient 429/retry message, so this verifies the workflow change did not break normal assembly. The retry path itself remains conditionally exercised only when a recognized transient dependency/network error occurs.
- PR #591 remains draft. This does not complete issue #120's command-by-command handler authorization, consent, path scope, cancellation and receipt acceptance criteria.


### 20.71 — Exact-head CI refresh and newly published RustSec findings — 8 December 2026

- Public PR #591 exact head `9935a2c9741e99cde7c56eb679baf23a48fbade7`: all eight applicable workflows completed successfully (UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, filesystem handle-race, IPC policy/manifest parity and security-sensitive change watch). Unsigned preview installers were skipped by design. This supersedes the earlier pending status in section 20.70. The bounded Android retry path was not triggered on this run; normal APK assembly passed.
- Public register PR #588 exact head `3890f35d2aa2f45f9cf106926625e0f29550e391`: SBOM, CodeQL, installer-size audit and security watch passed; UJANI CI failed in its Rust dependency audit. The audit reports three new advisories against locked `serde_json 1.0.154`: RUSTSEC-2026-0659 (patched >=1.0.156), RUSTSEC-2026-0649 (patched >=1.0.157), and RUSTSEC-2026-0650 (patched >=1.0.157). Use >=1.0.157 to cover all three. This is actionable and tracked by issue #542; do not suppress advisories or hand-edit Cargo.lock. Regenerate the lockfile with Cargo in a compatible environment and run locked workspace/desktop tests, Clippy, RustSec and native CI. This docs branch is not all-green and remains draft.
- Public #120 remains open: #591 verifies global pre-dispatch denial and explicit policy mapping, not complete per-handler capability/consent/path-scope/cancellation/receipt coverage. #592's metadata-only receipt and source-order guards remain partial evidence, not runtime authorization proof.
- No Public application PR was merged. No physical-device verification, signing or release readiness is asserted.


### 20.72 — Shared serde_json RustSec remediation found on active implementation branches — 8 December 2026

- Follow-up inspection of current open implementation branches found the required generated lockfile update already present in two independent Public PRs: #593 head `df9afd379fd535efee1a4c39c7073ca907de59d1` and #595 head `71a7baa54dbb832d66d557be3a5928460e19c6d2`. Both update the root and desktop `Cargo.lock` entries from `serde_json 1.0.154` to `1.0.157` with the same crate checksum; the update is generated and not hand-edited.
- Exact-head hosted CI for #593: all nine applicable workflows passed; unsigned preview installers skipped by design. #593 also contains the distinct bounded folder-import capability-snapshot reuse change.
- Exact-head hosted CI for #595: all eight applicable workflows passed; unsigned preview installers skipped by design. #595 also contains the distinct Ollama model-pull progress parser regressions.
- The three new serde_json advisories from section 20.71 are therefore remediated in both open PR branches, but not yet in Public `main`. Avoid creating a third duplicate lockfile PR. Coordinate review/merge order so the identical two lockfile hunks are not treated as separate remediations; keep #542 open until the fix reaches main and current-main RustSec is re-run. Earlier yanked/unmaintained warnings in #542 remain separate.
- PR #593 and #595 are divergent branches from current main, each carrying the same two lockfile updates plus distinct code. Do not merge either solely on the basis of the other branch's CI; each exact head has its own green hosted checks. No merge or device verification is asserted.


### 20.73 — Peer-trust and identity side-effect ordering guards — 8 December 2026

- Extended Public PR #591 `scripts/check_sensitive_command_receipts.py` with ordered guards for five sensitive functions:
  - `enroll_trusted_peer`: native owner confirmation → receipt reservation → trusted-peer insert.
  - `revoke_trusted_peer`: native owner confirmation → receipt reservation → peer revocation update.
  - `verify_and_claim_peer_envelope`: receipt reservation → immediate transaction → payload/signature validation → replay nonce claim → commit.
  - `rotate_device_identity`: native confirmation → receipt reservation → cross-process lock → identity re-read/match → OS credential-vault write.
  - `sign_peer_task_envelope`: native confirmation → nonce generation → envelope signing/key use.
- Commit: `d4d44a4ff812d5ac153df41cd446752dd2962c3c`. Direct source-order preflight found all required markers in the expected order. This is a static source guard, not a runtime Tauri invocation test.
- Exact-head CI on this SHA: IPC policy/manifest parity and security-sensitive change watch passed; UJANI CI, Android, CodeQL, SBOM, filesystem handle-race and installer-size checks were in progress/queued at refresh. No all-green claim for the new head.
- This closes one more ordering gap within #120 but does not complete the command-to-capability matrix, every handler's runtime consent/capability enforcement, path-scope validation, alternate invocation coverage or device-owner UI behavior. Keep #120 open and PR #591 draft.


### 20.74 — Public RustSec remediation deduplicated across P0 and feature branches — 8 December 2026

- Further branch comparison confirms Public PR #591 also carries the generated root and desktop lockfile update `serde_json 1.0.154 → 1.0.157`, with the same checksum already recorded for #593/#595. Both lockfiles on #591 were checked directly; both resolve 1.0.157.
- Exact-head Rust dependency audit passed on PR #591 head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`. Its remaining platform/security workflows were still running/queued at refresh.
- Three divergent PRs (#591, #593, #595) therefore carry one identical dependency remediation alongside distinct code. Prefer #591 as the first candidate because it is the P0 IPC boundary work. After one lockfile-bearing PR reaches main, remove the duplicate lockfile hunks from the other feature branches and rerun their exact-head CI; do not count duplicate copies as separate fixes.
- Issue #542 remains open until the fix is on main and current-main RustSec confirms the advisories are gone; earlier yanked/unmaintained warnings remain separate.


### 20.75 — Cross-repository engineering refresh — 8 December 2026, late run

- Live default branches remain Public `main` `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c` and Enterprise `main` `f008dbb45f2d0138cc64872cb883aac32b58fa71`. Neither default branch changed during this run.
- Public PR #591 current head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`: UJANI CI, Android native compatibility, CodeQL, SBOM, filesystem handle-race, IPC policy/manifest parity and security watch passed; installer-size audit was cancelled. The current branch contains the policy classification semantic guard and side-effect ordering checks recorded above. Keep #120 open: static source-order and global pre-dispatch checks do not prove every handler's runtime consent, capability, scope and receipt behavior.
- Public PR #593 current head `df9afd379fd535efee1a4c39c7073ca907de59d1`: all nine applicable hosted workflows passed, including UJANI CI, native Linux/macOS/Windows tests, Android compatibility, CodeQL, SBOM, installer-size, IPC parity and filesystem handle-race; unsigned preview installers skipped by design. This branch includes bounded folder-import capability snapshot reuse.
- Public PR #595 current head `71a7baa54dbb832d66d557be3a5928460e19c6d2`: all eight applicable hosted workflows passed (UJANI CI, Android compatibility, installer-size audit, filesystem handle-race, CodeQL, SBOM and security watch); unsigned preview installers skipped by design. The test-only Ollama progress parser change is exact-head CI-verified, but does not prove installed-device model-pull consent/receipt wiring. The RustSec failure and cancelled macOS installer job described below belong to the Public register PR #588 head `7307a967df8e1b633db7d898dfca7592c37785e0`, not PR #595.
- Public #591, #593 and #595 contain the same generated root/desktop lockfile change to `serde_json 1.0.157`. This is one dependency remediation duplicated across divergent PRs, not three fixes. Keep #542 open until a reviewed branch lands on main and current-main RustSec passes; also track the older unmaintained/yanked dependency findings separately.
- Public PR #588 register branch latest head `7307a967df8e1b633db7d898dfca7592c37785e0`: current UJANI CI failed at Rust dependency audit and installer-size run failed because macOS installer job was cancelled. CodeQL, SBOM and security watch passed. Documentation-only changes do not waive these checks; keep draft.
- Enterprise PR #457 current head `960c390c82ba6c7c3383072b0f197e6a2b140802`: all six applicable hosted workflows passed (Enterprise CI, customer-hosted HTTP adapter, RustSec, CodeQL, SBOM, security watch). It contains the Public-local-only model inventory v2 test vector, validator parity changes and generated `serde_json 1.0.157` updates in both lockfiles.
- Enterprise PR #454 current head `b8656dea14fcbb65db955f97e8070a6d7a411ac6`: all six applicable workflows passed, including customer-hosted HTTP adapter, Enterprise CI, RustSec, CodeQL, SBOM and security watch. It also carries the same two `serde_json 1.0.157` lockfile updates as #457. Treat this as duplicate dependency remediation; do not count it twice. Prefer the feature-bearing #457 as the dependency/validator candidate, then refresh #454 against the resulting main before any merge.
- Enterprise PR #451 current head `33b3f4fcbefa97ea76b7163b48d8dfa7124b3e17`: Enterprise CI, RustSec, CodeQL, SBOM and security watch passed, but the customer-hosted HTTP adapter workflow failed at `cargo fmt --check`; adapter tests and Clippy did not execute on this head. Fix formatting on the existing branch and rerun all exact-head checks. No production PostgreSQL adapter or live identity provider is implied.
- Enterprise scheduled RustSec audit on main `f008dbb45f2d0138cc64872cb883aac32b58fa71` failed on `serde_json 1.0.154`; the patched `1.0.157` update is present on #454 and #457 but not main. Unmaintained `zbus_names`, `zvariant` and `zvariant_derive` warnings remain separately tracked in issue #414; no suppressions applied.
- Shared task-contract v1, validator and model/runtime inventory v2 schema parity remain unchanged. Descriptor/schema parity is not live interoperability. Legacy peer-envelope/WorkloadManifest adapters, authenticated intake, atomic dual-consent/replay/resource admission and receipt v2 envelope/operation binding remain open.
- No merges, releases, branch deletions, device verification or remote-execution enablement occurred in this run. Public remains pre-release; Enterprise remains pre-alpha. 


### 20.76 — Enterprise transaction-adapter formatting correction recorded — 8 December 2026

- Enterprise PR #451 failed its customer-hosted HTTP adapter workflow at `cargo fmt --check` on head `33b3f4fcbefa97ea76b7163b48d8dfa7124b3e17`; HTTP tests and Clippy were skipped on that head. Other listed workflows (Enterprise CI, RustSec, CodeQL, SBOM and security watch) passed.
- Applied a narrow formatting-only candidate correction on the existing PR branch: commit `b505e1b0d173bd7d07a8d6cdf51e86ade0d15106`, adding the missing blank separator between adjacent transaction tests. No runtime code or assertions changed.
- Exact-head workflows on `b505e1b0d173bd7d07a8d6cdf51e86ade0d15106` were queued at the latest poll (HTTP adapter, Enterprise CI, RustSec, CodeQL, SBOM and security watch). The formatting issue is not considered resolved until the adapter workflow passes and executes tests/Clippy on this exact SHA.
- The cross-repository and Enterprise backlog documents have been updated in their existing PR branches; those register commits also require their own exact-head CI.


### 20.77 — Exact-head CI correction and Public installer retry — 8 December 2026

- Corrected section 20.75: the RustSec failure and cancelled macOS installer run belonged to Public register PR #588 head `7307a967df8e1b633db7d898dfca7592c37785e0`, not model-pull PR #595.
- Public PR #595 exact head `71a7baa54dbb832d66d557be3a5928460e19c6d2` has all eight applicable hosted workflows successful; unsigned preview installers skipped by design.
- Public PR #591 exact head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`: UJANI CI, Android, CodeQL, SBOM, filesystem handle-race, IPC parity and security watch passed. Windows and macOS installer jobs passed. The cancelled Ubuntu installer-size job was re-run and remained in progress at latest poll; do not mark installer-size fully passed until it completes.
- Public register PR #588 latest head `530499264c9651fb70dddca5ef37fe5354bfe218` and Enterprise backlog PR #454 latest head `9cc363079f14faf5855b6d0edd759615432955ad` have new exact-head workflows pending/queued. Prior-head results are not carried forward.
- Public #120 and Enterprise #90 received corresponding evidence comments. No merge or release was performed.


### 20.78 — Enterprise async transaction formatter follow-up — 8 December 2026

- PR #451's first follow-up commit `b505e1b0d173bd7d07a8d6cdf51e86ade0d15106` did not resolve `cargo fmt --check`. The exact failed job log showed five remaining rustfmt-only differences in `apps/control-plane/src/tenant_transaction.rs`: one function signature wrap, two constructor wraps, one assertion wrap and one method-call wrap. Adapter tests/Clippy remained skipped.
- Applied those five exact formatter-requested changes on the same branch in commit `b67654a9d0be34bb40e29469654d7320032a69cd`. No runtime behavior or test assertions changed.
- Exact-head workflows for `b67654a9d0be34bb40e29469654d7320032a69cd` were queued/pending at latest poll: customer-hosted HTTP adapter, Enterprise CI, RustSec, CodeQL, SBOM and security watch. No pass is claimed until exact-head checks finish.


### 20.79 — 9 December live-head reconciliation

- Public default branch `main` is `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`. Its latest scheduled parser fuzz smoke passed for `image_header` and `pdf_text`; scheduled CodeQL passed. Scheduled UJANI CI run `48066788416` failed its locked RustSec audit with three `serde_json` advisories: RUSTSEC-2026-0659, RUSTSEC-2026-0649 and RUSTSEC-2026-0650. The failure is on main, not a failure of the PR #591 patched lockfiles.
- Public PR #591 exact head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`: all nine applicable hosted workflows passed, including Rust/native CI, Android, IPC manifest parity, filesystem handle-race, CodeQL, SBOM, security watch and installer-size audit. It carries the preferred P0 IPC dispatch gate plus the `serde_json 1.0.157` root/desktop lockfile remediation. Independent review remains absent; do not merge yet.
- Public PR #592 exact head `cafe0f72155c90e3f5cf4b99012ef1988de14c33`: all nine applicable workflows passed. It adds selected-folder receipt minimisation (no names, paths or content hashes), source-order guards and negative tests for folder/history/cloud paths. These tests do not complete the full handler-by-handler #120 audit.
- Public PR #594 exact head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: all eight applicable workflows passed. It moves history listing/maintenance off runtime threads; no device verification claimed.
- Public register PR #588 exact head `54c852092c6d8bf0fb5513e2ba8215418044ee31`: Rust lint, frontend audit/build, workflow lint and Linux/macOS/Windows native tests passed; locked RustSec failed due the current base-main advisories. Ubuntu and Windows installer builds passed; macOS installer retry was in progress at latest poll. Register remains draft and must be refreshed after dependency remediation is merged.
- No Public merge/release was performed. Public remains pre-release; issue #120 and #70 remain open.

### 20.80 — 9 December Enterprise live-head reconciliation

- Enterprise default branch `main` is `f008dbb45f2d0138cc64872cb883aac32b58fa71`. Scheduled Enterprise CI `48200542874` passed, scheduled CodeQL `48176826204` passed, but scheduled RustSec `48081570789` failed. PRs #455/#457 carry the same `serde_json 1.0.157` lockfile remediation; coordinate one canonical merge path.
- Enterprise PR #451 exact head `b67654a9d0be34bb40e29469654d7320032a69cd`: customer-hosted HTTP adapter formatting/tests/Clippy passed; RustSec, CodeQL, SBOM, security watch passed; full Enterprise CI completed with Linux, Windows, macOS and PostgreSQL 16/17 jobs passed after retrying the cancelled macOS job. This verifies the injected async transaction seam and fake-backed transaction tests only, not a deployed PostgreSQL/OIDC service.
- Enterprise PR #455 latest head `5297388d75f22596628eb2e37f61848a8c18ddba`: added strict HTTPS issuer authority validation for OIDC policy configuration, with malformed DNS, IPv4, IPv6 and port negative cases. Exact-head Enterprise CI, adapter, lease-revocation, RustSec, CodeQL and SBOM workflows were in progress; security-change watch passed. Do not claim the new tests passed until all finish.
- Enterprise PR #457 exact head `960c390c82ba6c7c3383072b0f197e6a2b140802`: all six applicable workflows passed, including validator parity, CI, adapter, CodeQL, RustSec and SBOM. It remains a model-inventory validator parity change, not live authenticated inventory ingestion.
- Enterprise backlog PR #454 exact head `e16f47053afbc8d95eef5cc28e6fff8b6227166d`: Linux/Windows policy and PostgreSQL 16/17 tenant-isolation jobs passed; macOS policy rerun was in progress. Documentation CI also has the RustSec dependency issue until the canonical lockfile fix reaches main.
- No Enterprise merge/release was performed. Remote execution remains disabled. Concrete OIDC/JWKS callback, PostgreSQL service repository/pool, production key custody, independent anti-rollback anchor, service deployment and recovery drills remain open.


### 20.83 — 9 December follow-up integration/regression pass

- Current Public main remains `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`. Current Enterprise main remains `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- Cross-repository artifact comparison confirms the model/runtime inventory v2 JSON Schema is byte-identical in both repositories (blob SHA `6f1d5a6dd3b70a4b5e78203a20a67b71ed35a489)); the personal-to-enterprise task-contract v1 schema is also byte-identical (blob SHA `566a0d72babd58636a3ef40e55b5c44168776522`). The common model/runtime v2 reference vector is byte-identical (blob SHA `7d3bc7b6990d0572547e2312a97032f5486539a8`). Both task-contract validator scripts have the same blob SHA `d24164e6a69912f7504043440116b2f18a2a0f0c`. No schema-byte incompatibility is evidenced; the remaining gap is producer/consumer runtime workflow and integration verification, not contract duplication.
- Public #593 exact head `df9afd379fd535efee1a4c39c7073ca907de59d1`: all 23 checks completed (22 success, one skipped), including Linux/Windows/macOS native tests, handle-race tests, installers, RustSec, CodeQL, Android compile, frontend audit, SBOM and manifest parity. Its compare against #592 head shows 22 commits ahead and 37 behind current main; it touches the same folder-import source as #592. Treat as stale and overlapping; rebase after the P0 IPC candidate and #592 sequencing is settled, then remove duplicate lockfile changes.
- Public #595 exact head `71a7baa54dbb832d66d557be3a5928460e19c6d2`: 21 checks passed and one unsigned-preview installer matrix was skipped; includes all three native OS test jobs, all three installer builds, Android compile, RustSec, CodeQL, SBOM, handle-race and frontend audit. Its Ollama progress parser tests are independent of folder import; PR remains draft/no independent review.
- Public #592 exact head `0c9f1de20bb418ed0902672b133e21cbe192574e`: at latest poll 6 checks passed, one neutral CodeQL result, nine in progress and six queued; no failed check yet. Do not call it green until all required checks complete and inspect any neutral CodeQL details.
- Enterprise #457 exact head `960c390c82ba6c7c3383072b0f197e6a2b140802` and #458 exact head `c081aeb6c15e76ce7c4eba2cc807f938244ad2e2`: all 12 checks passed on each head. #457 adds the Public local-only v2 fixture and validator parity; #458 asserts no-store/cache/CSP/nosniff/referrer/Vary protections on success, 401, 404 and service-error responses. Both remain drafts and carry duplicate lockfile hunks.
- Enterprise #455 latest head is `d3e2855818e0bd6a36f1310b2b577f71f3a55b7f`; it includes the strict OIDC issuer authority validator and negative cases. Latest exact-head poll: one completed success, two in progress and nine queued. No failure observed; CI is not complete.
- No merges or releases. All PRs without independent review remain unmerged. Unsigned installer CI is not production signing.


### Release-readiness refresh — 9 December 2026

- Public #591 exact head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`: all currently reported workflows completed successfully, including UJANI CI, CodeQL, SBOM, Android compatibility, IPC manifest parity, filesystem handle-race regression, installer-size audit and security-change watch. Unsigned-preview installer workflow is skipped by design. No independent review is recorded; do not merge until reviewed.
- Public #590 exact head `f3534c3fa22530c4b5765d5b2eeae14631624a73`: required automated workflows completed successfully; unsigned-preview installer workflow skipped. Physical Linux PDF isolation/device verification and independent review remain outstanding. Windows/macOS PDF extraction remains explicitly unavailable pending worker isolation.
- Public #592 exact head `0c9f1de20bb418ed0902672b133e21cbe192574e`: CI, CodeQL, SBOM, Android, IPC parity, handle-race and security-watch workflows passed. Installer-size audit: Linux and macOS builds passed; Windows build was still running at this refresh. Keep draft until all platform jobs finish and review occurs.
- Public #593 exact head `df9afd379fd535efee1a4c39c7073ca907de59d1` is current against main SHA `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`, but diverges from #592 (22 commits ahead / 37 behind #592 head) and both change `folder_import.rs`. #593 also contains duplicate lockfile hunks. Do not merge before #592; then rebase/reconcile and rerun full CI.
- Public #595 exact head `71a7baa54dbb832d66d557be3a5928460e19c6d2`: all reported workflows passed except unsigned-preview installer matrix, which is skipped. No independent review is recorded.
- No Public PR was merged; no release or signed installer was published. All green CI results are commit-specific and do not replace reviewer or physical-device verification.


### Release-readiness correction — Public #592 completed

- Public #592 exact head `0c9f1de20bb418ed0902672b133e21cbe192574e` has now completed all reported required workflows successfully: UJANI CI, CodeQL, SBOM, Android compatibility, IPC manifest parity, filesystem handle-race regression, installer-size audit (Linux/Windows/macOS) and security-sensitive change watch. The unsigned-preview installer workflow is skipped by design.
- #592 was moved from draft to ready-for-review. It is not merged and has no recorded independent review.
- #593 must remain sequenced after #592 because the branches diverge and overlap in `folder_import.rs`; #593 needs rebase/reconciliation and duplicate lockfile cleanup after #592 integration. Green checks on #593's earlier head do not validate the combined changes.


### Release gate refresh — 9 December 2026 (second verification pass)

- Re-polled exact PR heads. Public #590 `f3534c3fa22530c4b5765d5b2eeae14631624a73`, #591 `d4d44a4ff812d5ac153df41cd446752dd2962c3c`, #592 `0c9f1de20bb418ed0902672b133e21cbe192574e`, #594 `f57495c3a8499e10ea28d21150e6a2b39643bf47`, and #595 `71a7baa54dbb832d66d557be3a5928460e19c6d2` each show all reported applicable required workflows completed successfully. Unsigned-preview installer workflow is skipped by design; it is not a signed release artifact.
- #591, #592, #594 and #595 are ready for review; #590 is also ready for review. No independent review submissions were present at this poll. Do not merge solely on CI.
- #592 all-platform installer-size jobs (Linux, Windows, macOS) passed. #593 remains draft and blocked on sequence: it overlaps #592 in folder-import code and must be rebased/reconciled after #592 integration, with duplicate lockfile hunks removed and full checks rerun.
- Issue #120 remains open. #591 improves global IPC dispatch denial before handler invocation; it does not complete the full per-command capability/consent/receipt audit. Continue command-by-command review only after the P0 IPC boundary is independently reviewed and safely integrated.
- Public remains a candidate for controlled test release only after review, integration, device verification and packaging gates. No merge, signed release or publication is claimed.


### 9 December 2026 — Enterprise OIDC membership query consolidation

- Enterprise PR [#455](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/455) now includes a narrow migration/query improvement at head `61b6e55800190f4086affe1b0609b61b5e9dc60c`: the authoritative membership resolver computes match cardinality and the selected tenant-local identity fields in one aggregate query, avoiding a second indexed membership lookup.
- Added a static regression guard in `scripts/validate_customer_hosted_migration.py` requiring the aggregate query shape and rejecting the prior separate value-lookup shape.
- Exact-head CI at this refresh: device-authority lease revocation and security-change watch passed; Enterprise CI, customer-hosted HTTP adapter, CodeQL, Rust dependency audit and SBOM were still running. No full green result is claimed for this SHA.
- An earlier intermediate checker revision failed because its text matcher also matched the SELECT inside the aggregate subquery. The matcher was narrowed to the actual second-query assignment pattern and its source newline escaping was corrected. The failed intermediate run is superseded; current-head checks must finish before verification is claimed.
- This remains a database resolver foundation, not an OIDC provider, production membership service or deployed control plane. No customer IdP/JWKS, production pool, TLS host, protected key custody or external anchor is claimed. PR #455 remains unmerged; remote execution and Collective Defence remain disabled.


#### Enterprise #455 current-head CI refresh — 9 December 2026

- Current PR #455 head remains `61b6e55800190f4086affe1b0609b61b5e9dc60c`.
- Enterprise CI passed on Ubuntu, macOS and Windows; PostgreSQL 16 and 17 tenant-isolation jobs passed; customer-hosted HTTP adapter tests and dependency-audit job passed; RustSec, SBOM, device-authority lease-revocation and security-change-watch workflows passed.
- Enterprise CodeQL was still in progress at this poll. Therefore the complete workflow set is not yet marked green. No merge or independent review is recorded.


#### Enterprise #455 final exact-head CI result — 9 December 2026

- Enterprise #455 head `61b6e55800190f4086affe1b0609b61b5e9dc60c` now has all seven reported PR workflows completed successfully: Enterprise CI, customer-hosted HTTP adapter, RustSec dependency audit, CodeQL, SBOM, device-authority lease revocation and security-sensitive change watch.
- Enterprise CI includes successful Ubuntu, macOS and Windows policy test jobs and PostgreSQL 16/17 tenant-isolation jobs. The HTTP adapter workflow's test and dependency-audit jobs passed.
- PR #455 remains open and unmerged, marked ready for review. GitHub reports mergeable=true, but no independent SQL/RLS/security review is recorded. Do not merge solely because CI is green.
- The aggregate membership query and validator are CI-verified on this head; this is not evidence of customer IdP/JWKS, production membership repository/pool, production HTTPS service, protected key custody or independent rollback anchor.


### 9 December 2026 — active Public PR integration overlap matrix

The following open PRs have successful independent exact-head checks where recorded above, but their file overlap requires controlled sequencing and combined target-branch CI. No merge is authorised by this register entry.

| PRs | Shared paths / overlap | Integration rule |
|---|---|---|
| #590, #591, #592, #593 | `apps/desktop/src-tauri/src/lib.rs` | Reconcile all handler/policy changes on one target branch; rerun full CI and IPC/security guards after each combined integration. |
| #592, #593 | `folder_import.rs`, `lib.rs`, lockfiles and IPC/security checker scripts | Integrate #592 first only after review; rebase/reconcile #593 afterwards and remove duplicate lockfile changes. |
| #592, #594 | `history.rs` and security checker scripts | Combine the history maintenance and runtime-thread offload changes; preserve receipt-before-write ordering and async worker checks. |
| #590, #593 | native command security-map checker/test paths | Retain both the PDF capability behavior and command-map guard; rerun parser/manifest parity on the combined tree. |
| #591, #592, #593, #594 | security receipt / IPC boundary checker scripts | Resolve checker changes without dropping any required command coverage or weakening fail-closed assertions. |
| #591, #592, #593, #595 | root and desktop Cargo lockfiles | Consolidate the patched `serde_json` and any other dependency updates once; regenerate and audit the final lockfiles, do not hand-edit or duplicate hunks. |

PR #595's `ollama.rs` change is otherwise a separate implementation path, but its lockfile edits still need the shared dependency reconciliation. Keep all PRs open and unmerged until the combined branch passes required checks and review. Public #120 remains open; #591 is a global dispatch-denial slice, not completion of the command-by-command consent/receipt audit.


### 9 December 2026 — IPC authorization/receipt audit increment (Public PR #591)

- Added an ordered source-regression contract for `pull_ollama_model` in `scripts/check_sensitive_command_receipts.py`.
- The guard now requires: download preflight; Fortress/Smart mode restrictions; active-task registration; native consent; explicit denial handling; cancellation check; pending-receipt flush; durable receipt-slot reservation; Ollama pull; and outcome receipt persistence, in that order.
- This closes a specific source-regression gap in issue #120 for model-download authorization and receipt ordering. It is not the full command-by-command authorization audit, and the static guard is not a substitute for runtime consent/receipt durability testing.
- Commit: `e9a27144fb18e37960c77db0c050164e4a9fb441` on PR #591. Exact-head CI, IPC manifest parity, CodeQL, SBOM and platform checks were queued/in progress at register update; no pass claimed.


#### Public PR #591 exact-head CI refresh — 9 December 2026

- Current code head remains `e9a27144fb18e37960c77db0c050164e4a9fb441`.
- Security-sensitive change watch and SBOM completed successfully. Android native compatibility and filesystem handle-race matrix were still running; core UJANI CI, CodeQL and native IPC manifest parity were queued. Unsigned preview installer workflow was skipped by design.
- The new model-download receipt-order guard has not yet been marked CI-verified; wait for the parity/core checks to complete.

## 9 December 2026 — open PR and functioning audit

- Live GitHub search returned 22 open pull requests in UJANI Public AI at this audit; 4 are drafts. This is an open-PR count, not a merge-ready count.
- PR #591 exact head `e9a27144fb18e37960c77db0c050164e4a9fb441`: UJANI CI, CodeQL, SBOM, Android native compatibility, native IPC manifest parity, filesystem handle-race regression, installer-size audit and security-sensitive change watch all passed. Unsigned preview installer skipped by design.
- PR #591 remains unmerged and requires independent review. Issue #120's full command-by-command capability/consent audit and runtime/device/XSS verification remain open; passing CI does not prove end-to-end runtime security.
- Related open Public PRs have overlapping source/lockfile areas (notably #590–#595); retain the previously documented integration order and do not merge duplicate lockfile hunks without rebasing and exact-head CI.

## 9 December 2026 — follow-up checker hardening

- Public PR #591 now includes commit `3cb9a927d7f8a84179d0218493755c5e821825f1`: removed a duplicate `("lib.rs", "pull_ollama_model")` key from `REQUIRED_POLICY_MARKERS`. The duplicate key had silently overwritten the longer model-download preflight marker tuple in Python. Added an AST-based self-check that rejects duplicate literal dictionary keys before the receipt/policy checks execute.
- New exact-head workflows were triggered for #591. Android compatibility and installer-size audit were in progress; SBOM, IPC manifest parity, filesystem race tests and CodeQL were queued at register time. No passing result is claimed for this new head yet. The earlier head's checks remain green but do not validate this follow-up commit.
- This is a checker-coverage correction, not evidence that all model-download runtime paths have been independently exercised. Keep #120's handler-by-handler and real-device validation open.
- Follow-up test commit `d56b372ecb3e4568f0f3475c5470b8348478fd36` adds `scripts/test_sensitive_command_receipts.py`, covering both detection of a deliberately duplicated tuple key and the current checker's no-duplicate invariant. The PR #591 head is now this commit; exact-head CI must complete before this checker fix is considered verified.
