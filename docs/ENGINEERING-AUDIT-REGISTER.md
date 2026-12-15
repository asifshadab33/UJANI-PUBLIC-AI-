# UJANI Engineering Audit & Implementation Register

**Canonical cross-project register**  
**Last reconciled:** 5 December 2026  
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

## 9 December 2026 — late-run live evidence refresh

This section supersedes older PR/head snapshots above where they differ. Evidence was read from GitHub after the earlier Public, Enterprise and integration automation sessions. It does not change the product release gates.

### Current default branches

| Repository | Default branch SHA | Exact-head automated evidence |
|---|---|---|
| Public AI | 0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a | Main push CI, SBOM, native IPC policy/manifest parity and CodeQL passed. |
| Enterprise AI | c5ba8056d1aee7160c74d1fbcd72ec84fcf3ec8a | Main push CI, customer-hosted HTTP adapter, SBOM, CodeQL and Rust dependency audit passed. |

### Open Public PR evidence

| PR | Head SHA | Evidence / disposition |
|---|---|---|
| #591 | d56b372ecb3e4568f0f3475c5470b8348478fd36 | UJANI CI, handle-race, Android compatibility, CodeQL, installer-size, IPC parity, security watch and SBOM passed; unsigned preview installer skipped. Base is stale versus current main; GitHub reports not mergeable. No submitted review recorded. |
| #593 | aaf1e099b3b714a26e59e4b927db30dd27146d73 | UJANI CI, handle-race, Android compatibility, CodeQL, installer-size, IPC parity, security watch and SBOM passed; unsigned preview installer skipped. Base is stale/diverged from current main (25 ahead, 2 behind); not mergeable. Do not merge without careful rebase/integration because #600 and #599 changed overlapping native surfaces. |
| #596 | c65c7e750c4f03ada2859e6f56f82d2dbea36522 | Documentation snapshot is stale against current main and should be superseded by this refresh; keep unmerged. |
| #599 | e381b8f285ea7995d7fef544bf368cb241feb2f0 | UJANI CI, CodeQL, SBOM, Android compatibility, IPC parity, installer-size and security watch passed; unsigned preview installer skipped. Base SHA is stale; review and rebase still required. No submitted review recorded. |
| #600 | 61f6c66132111269cd422f0495fbcf07a943ad87 | UJANI CI, CodeQL, SBOM, Android compatibility, IPC parity, installer-size and security watch passed; unsigned preview installer skipped. Based on current main and reported mergeable; marked ready for independent review after all named exact-head workflows passed. No submitted review recorded. |

The #591 lockfile remediation, #593 selected-folder operation and #600 global dispatch gate are complementary but overlapping on lib.rs/security-checker surfaces. Avoid independent lockfile copies and reconcile changes against current main before integration. Issue #120 remains open: these are first-layer and selected-command improvements, not completion of every command's capability, consent, scope, cancellation and receipt boundary.

### Open Enterprise PR evidence

| PR | Head SHA | Evidence / disposition |
|---|---|---|
| #453 | ad0ef205684d55ae341f2b48bd6b2d2593a4741d | Current base SHA matches Enterprise main and PR is reported mergeable; exact-head workflow evidence was not retrievable in this refresh. Do not infer green CI. |
| #458 | e7d808de205906b0eccaae337ca6916d6aa77fcd | Enterprise CI, HTTP adapter, SBOM, CodeQL, RustSec and security watch passed on this head. Its base SHA is stale; rebase and rerun before review/merge. |
| #460 | 40126b589ef114a8438d409cc54b9098eca8a9cc | HTTP adapter, SBOM, CodeQL, RustSec and security watch passed. Enterprise CI's macOS policy job was cancelled; failed-job rerun was accepted and is queued. Not green until the rerun completes. Draft; no submitted review recorded. |

Enterprise #451 is closed/merged and its transaction-boundary code is on main; that is a provider-neutral seam, not a production PostgreSQL adapter. #353 (authenticated service identity) and #356 (independently administered monotonic checkpoint anchor) remain open. No production OIDC IdP, external anchor, protected deployment key custody or customer-hosted deployment validation is evidenced. Remote execution remains disabled.

### Ordered master backlog — current

1. Public P0 — #120: complete per-command native authorization and consent matrix; integrate the dedicated file.import.selected change only after resolving #593's two-commit main divergence and re-running exact-head checks; verify denial-before-side-effect and receipt coverage for every sensitive handler.
2. Enterprise P0 — #353/#356: implement the production customer-hosted identity and transaction composition plus independently administered monotonic checkpoint provider; keep all authority transitions fail-closed pending end-to-end evidence.
3. Enterprise P0 — lease/admission: connect authenticated device identity, owner/admin consent, replay claims, resource limits, transactional leases, cancellation/revocation and signed receipts in one authoritative path. Keep remote execution disabled.
4. Integration P1: exercise shared task-contract v1 and model-inventory v2 with real cross-language canonicalization/signature/receipt verification; schemas are fixtures/contracts, not a live service.
5. Model intelligence P1: Public user-selected Ollama model-to-inference workflow; Enterprise authenticated, enrolled-device-only inventory intake/read projection. Preserve privacy and owner choice.
6. Release P0: PDF worker OS isolation, filesystem/platform tests, signed installer/reproducible release and physical-device verification for Public; production key custody, isolation and recovery for Enterprise.

### Evidence labels and restrictions

- CI-verified applies only to the exact SHA and named workflow above. Skipped unsigned preview installers are not signed release evidence.
- Integration-verified and Device-verified are not claimed for the cross-product workflow or physical devices.
- No PR was merged in this refresh. No branch was deleted. No release was published.



## 10 December 2026 — daily implementation and regression pass

### Current baseline and earlier-run reconciliation

- Public `main`: `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a`; Enterprise `main`: `c5ba8056d1aee7160c74d1fbcd72ec84fcf3ec8a`.
- Earlier Public, Enterprise and integration automation sessions from 9 Dec were read before this run. They report the Public IPC work #599/#600, folder capability work #593, history runtime offload #594, Ollama progress hardening #595, Enterprise transaction cancellation rollback tests #460, and Enterprise inventory freshness ceiling #453. No duplicate implementation was started for those existing changes.
- Task-contract v1 remains byte-identical on both current main branches (blob `566a0d72babd58636a3ef40e55b5c44168776522`). No schema change was justified.

### New Public implementation — PR #602

- Branch: `fix/pdf-platform-capability-and-decode-guard-20261210`.
- Head: `d149aa6bd21b9bb3644e40c79adb1f12fee45ab8`.
- Files: `apps/desktop/src-tauri/src/lib.rs`, `scripts/check_native_command_security_map.py`, `scripts/test_native_command_security_map.py`.
- The PDF capability now reports `Unavailable` on Android, Windows and macOS where the required worker isolation is not implemented; Linux remains `Unknown` pending device-level enforcement probes. It does not claim PDF isolation is available.
- CI checker now enforces that the existing off-thread PDF decode is wrapped by the cancellation token and 30-second deadline. A regression test verifies an unbounded decode wait is rejected.
- Exact-head workflow state at 10 Dec 07:13 IST refresh: SBOM, security watch and IPC manifest parity passed; UJANI CI (including Linux/macOS/Windows native tests, Rust core/lint/dependency audit), Android compatibility, CodeQL and installer-size audit remained in progress. Unsigned preview installer was skipped by design. Do not call PR #602 green until all required jobs finish.
- This is a focused current-main integration of the safety slice from stale PR #590. #590 itself remains unmerged and non-mergeable because its base is stale; no wholesale old-file copy was made.

### Existing Public PR evidence

- #600 head `61f6c66132111269cd422f0495fbcf07a943ad87`: CI, Android compatibility, CodeQL, SBOM, IPC parity, installer-size audit and security watch passed. Current-main base and mergeable, but no submitted independent review recorded; not merged.
- #591/#593/#594/#595 remain stale-base branches. Their exact-head CI was green as listed in the previous section, but those results do not resolve divergence or authorize merge. #593 overlaps newer native IPC/security surfaces and needs careful rebase/cherry-pick.
- #599 exact-head checks passed but base SHA differs from current main; revalidate before merge.
- Issue #120 remains open. The global IPC dispatch gate and source-order receipt checks are only partial evidence; complete handler-by-handler capability, consent, scope, cancellation and receipt behavior is not yet established.

### Next Public P0/P1

1. Finish exact-head validation and review for #602; reconcile the stale #590 branch without duplicating the new current-main change.
2. Continue #120's per-command behavioral authorization/denial-before-side-effect audit, beyond static policy/source-order guards.
3. Integrate compatible #591/#593/#594/#595 work only after fresh main-based rebases and combined CI.
4. Continue actual Ollama model selection-to-inference workflow; no mock runtime capability claims.
5. Keep PDF disabled/unknown until platform-specific OS isolation is proven on physical devices.

### Evidence boundary

No PR was merged in this pass. No physical device, signed installer, PDF isolation enforcement, external model service, or release deployment was verified. Public remains not release-candidate ready.


## 10 December 2026 — exact-head verification correction

- Public PR [#602](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/602), head `d149aa6bd21b9bb3644e40c79adb1f12fee45ab8`, completed its exact-head hosted checks successfully: UJANI CI (Rust core, Rust lint, frontend build, native Linux/Windows/macOS tests, Rust/frontend dependency audits and workflow lint), Android compatibility, CodeQL, SBOM, IPC manifest parity, installer-size audit and security-sensitive change watch. The unsigned preview-installer workflow was skipped by design. PR #602 was marked ready for independent review; it remains unmerged and no independent review is recorded.
- PDF extraction remains unavailable on Android/Windows/macOS and unknown on Linux pending device-level isolation evidence. The new CI source guard verifies bounded/cancellable off-thread decoding; it does not prove OS isolation or physical-device behavior.
- Public PR #600 and #591 remain separate IPC-dispatch work; no new change here completes issue #120. The full per-command capability, consent, scope, cancellation and receipt audit remains open.
- No merge, branch deletion, signed installer or release publication occurred in this pass.


## 10 December 2026 — Public P1 reliability continuation

- Fresh-main PR [#603](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/603), head `2aec16de5ed637ed4c8c3294421f3edceb9e5221`, ports the focused history-listing worker offload from stale PR #594. It changes `history.rs` plus the two native IPC source-order guards and their regression fixture. It preserves the current-main encryption/key-loss checks, disabled-history early return, receipt reservation, bounded migration and retention behavior.
- #603 exact-head Android compatibility was in progress; UJANI CI, CodeQL, SBOM, IPC parity, installer-size and security-watch workflows were queued at the latest refresh. Unsigned preview installers were skipped by design. No predecessor #594 checks are carried forward.
- #603 is draft/unmerged; physical-device responsiveness and UI-freeze behavior remain unverified.
- #602 remains ready for independent review with its exact-head hosted checks passed; it is unmerged and does not close issue #120.
- Issue #120 remains open: runtime denial-before-side-effect evidence for every sensitive handler, alternate invocation review, and full capability/consent/scope/receipt matrix remain incomplete.


## 10 December 2026 — register correction after new PR runs

- Public #602 exact head `d149aa6bd21b9bb3644e40c79adb1f12fee45ab8` is fully hosted-green (native CI, Android compatibility, CodeQL, SBOM, IPC parity, installer-size and security watch); unsigned preview installers skipped. It is ready for independent review, with no submitted review/merge recorded.
- Public #603 exact head `2aec16de5ed637ed4c8c3294421f3edceb9e5221`: security watch, IPC manifest parity and SBOM passed; Android compatibility and installer-size were in progress; UJANI CI and CodeQL queued at latest refresh. The unsigned preview workflow was skipped. Draft and unmerged.
- Public register refresh PR #601 now carries this 10 Dec update on its docs branch; its own CI was still queued/in progress. The default-branch register has not changed until the docs PR is reviewed and merged.


## 10 December 2026 — receipt-ledger verification bounds

- Fresh-main Public PR [#604](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/604), head `279795757af474289ede9948c3f078329679e6d9`, enforces the existing 16 KiB receipt JSON and 10,000 retained-row limits during verification, checks SQLite BLOB byte length before Rust String allocation, caps archive JSONL lines, and adds regressions for oversized retained rows, over-capacity rows and oversized archive lines. The command map records the numeric limits for receipt verification/listing.
- PR #604 exact-head workflows had not yet been reported at this refresh. It remains draft/unmerged; no validation or merge is claimed.


## 10 December 2026 — latest Public CI snapshot

- PR #603 head `2aec16de5ed637ed4c8c3294421f3edceb9e5221`: Android compatibility, SBOM, IPC parity and security watch passed; installer-size audit and CodeQL were in progress; UJANI CI queued. Unsigned preview installers skipped. Draft/unmerged.
- PR #604 head `279795757af474289ede9948c3f078329679e6d9`: IPC manifest parity passed; SBOM in progress; UJANI CI, Android, CodeQL, installer-size and security watch queued. Unsigned preview installers skipped. Draft/unmerged.
- PR #602 head `d149aa6...` remains hosted-green and ready for independent review; CodeRabbit's free review allowance is rate-limited, and no independent review is submitted.
- PR #601 is the live register update branch; its own validation workflows remain queued/in progress. Default-branch register remains unchanged until review/merge.


## 10 December 2026 — regression failures and corrections

- Public PR #603 head `b30784035470f7b6ba8daf5f9ce7d3c9286ba224`: predecessor CI failed in `check_sensitive_command_receipts.py` because the checker still expected the old inline `list_task_history` implementation. The implementation now delegates to `list_task_history_blocking`; the checker now separately asserts the async `spawn_blocking` handoff and the blocking helper's read-only settings preflight → receipt → DB open → migration/retention → list sequence. New exact-head workflows are in progress; no pass yet.
- Public PR #604 head `033115412205651d6a8bf80618e08acc35b7068c`: predecessor Rust lint failed on one unnecessary `mut` in the oversized-receipt regression setup. Removed the mutability; Rust tests and all platform native tests had passed on the predecessor, but the correction requires fresh exact-head CI. The previous CI also passed Android, SBOM, IPC parity, CodeQL, installer-size and security watch.
- Both PRs remain unmerged. Their fresh exact-head CI is authoritative; predecessor successes are not transferred.


### Follow-up exact-head CI progress — 10 December 2026, 09:15 IST

- Public #603 head `b30784035470f7b6ba8daf5f9ce7d3c9286ba224`: the corrected sensitive-command receipt checker passed (Rust core tests job passed), React build, workflow lint, frontend dependency audit, SBOM, IPC parity and security watch passed. Native Windows/macOS/Linux, Rust lint/dependency audit, Android, CodeQL and installer-size checks remained in progress.
- Public #604 head `033115412205651d6a8bf80618e08acc35b7068c`: Android and CodeQL in progress; CI, Rust tests/lint, native platform tests, SBOM, IPC parity, installer-size and security watch queued. Unsigned preview installer job skipped by design. No full pass claimed.


## Additional implementation evidence — 10 December 2026

- PR #603 history-listing worker change: exact head `b30784035470f7b6ba8daf5f9ce7d3c9286ba224`; all returned exact-head workflows completed successfully (Rust/native CI, Android compatibility, CodeQL, SBOM, IPC parity, installer-size audit and security watch). Unsigned preview installer workflow was skipped by design.
- PR #604 receipt verification bounds: exact head `033115412205651d6a8bf80618e08acc35b7068c`; all returned exact-head workflows completed successfully (Rust/native CI, Android compatibility, CodeQL, SBOM, IPC parity, installer-size audit and security watch). Unsigned preview installer workflow was skipped by design.
- PR #605 adds a source-level CI guard requiring selected-folder import to emit a content-free `folder.import` execution receipt after bounded collection and before document processing; tests reject missing/late receipts and filename/content leakage. Head `9a1a4b5f6d85a1d69f83bacfa292401558f31dd4`; exact-head workflows had not yet appeared at this register update. Issue #120 remains open; this guard does not prove runtime invocation authorization or alternate-path coverage.
- No application PR was merged by this work. Independent review and device-level evidence remain outstanding.

## 5. Live reconciliation — 9 December 2026

Evidence was re-read from the live default branches and open pull requests. This section records repository state, not an assertion that open work is integrated.

### Public AI

- Default branch: `main`; exact head `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`.
- The current main head includes bounded in-memory IPC payload checks. The default branch remains unprotected (GitHub reports protection disabled and no required status checks), so repository governance is still a release-control gap.
- Issue [#120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) remains open. The command inventory and static parity guards are present, but they do not establish complete per-command runtime authorization, alternate-invocation coverage or installed-device behavior.
- High-priority open implementation PRs, all separate from main until merged:
  - [#591](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/591), head `d4d44a4ff812d5ac153df41cd446752dd2962c3c`: denied peer-preview IPC dispatch is blocked before handler side effects; the PR records exact-head hosted checks green, but independent review and merge are not recorded.
  - [#592](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/592), head `0c9f1de20bb418ed0902672b133e21cbe192574e`: receipt metadata minimisation and reservation ordering; exact-head hosted checks are recorded green; independent review and merge remain outstanding.
  - [#594](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/594), head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: history listing/maintenance offloaded from runtime threads; exact-head hosted checks are recorded green; physical responsiveness testing and review remain outstanding.
  - [#595](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/595), head `71a7baa54dbb832d66d557be3a5928460e19c6d2`: model-pull progress parsing regressions; exact-head hosted checks are recorded green; independent review remains outstanding.
  - [#590](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/590), head `f3534c3fa22530c4b5765d5b2eeae14631624a73`: PDF capability reports fail closed where platform isolation is unavailable; hosted checks are recorded green, but installed-package and device isolation evidence remains NOT RUN.
- Exact current-main push workflows for `f300f2510810e1abfa34c1a5a4a7f59c4a72fe8c`: UJANI CI, CodeQL, SBOM and native IPC policy-manifest parity all completed successfully. This does not include a platform installer build or device test. No local Rust/Cargo execution or physical-device verification was available in this session.
- Immediate Public order: (1) independent review/integration of the non-conflicting security/reliability PRs in dependency order; (2) continue #120 with a complete command-by-command authorization and denial-before-side-effect matrix; (3) close Ollama request/pull edge cases and lockfile advisories; (4) PDF OS-enforced isolation and filesystem/device verification; (5) installed-app navigation, cancellation and freeze recovery. Keep PDF extraction unavailable wherever isolation is not proven.

### Enterprise AI coordination snapshot

- Default branch: `main`; exact head `f008dbb45f2d0138cc64872cb883aac32b58fa71`.
- Exact current-main push workflows for `f008dbb45f2d0138cc64872cb883aac32b58fa71`: Enterprise CI, CodeQL, SBOM, Rust dependency audit and customer-hosted control-plane adapter all completed successfully. Separately, PR #454 head `8ba05cc77110e8dff42838cc93d6c61a1113747a` has a successful CI and security-change watch, while its CodeQL, SBOM, dependency audit and control-plane adapter workflows remain in progress; do not transfer those PR results to main.
- [#455](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/455) adds a least-privilege OIDC membership resolver, but production IdP integration and authoritative membership service evidence remain a gate. [#451](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/451) is a draft async tenant transaction boundary; it is not proof of a deployed customer-hosted service.
- Enterprise's urgent next blockers remain a real authenticated customer-hosted service, server-derived tenant/role context, authoritative identity membership, transactionally durable audit/consent/lease state, and production key custody. Remote execution and collective response remain disabled.

### Evidence classification

- **Implemented:** source changes present on a branch or default branch, as explicitly identified above.
- **CI-verified:** only where exact-head hosted workflow completion is recorded on the named PR head.
- **Integration-verified / Device-verified:** not inferred from source guards or hosted CI; these remain open unless separately evidenced.
- **Release-ready:** not asserted for either repository.


### Implementation continuation — 9 December 2026 (later refresh)
- Public PR [#592](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/592) merged by squash at `365ecf1520750ef7629f49687c085168af621649`, after its exact-head `0c9f1de20bb418ed0902672b133e21cbe192574e` passed UJANI CI, Rust lint/tests, CodeQL, SBOM, IPC parity, filesystem handle-race tests on Windows/macOS/Linux, Android compatibility, installer-size and security-watch checks. Unsigned preview installers were skipped by repository policy. The merge reduces receipt inputs for document/PDF/folder operations to operational metadata and byte lengths, excludes filenames/paths/content bytes, and tests receipt-reservation-before-mutation ordering. Post-merge main checks are running on merge SHA `365ecf1...`; Rust core tests, Rust lint, React build, dependency audits, SBOM and IPC parity had passed at last refresh; native Windows/macOS/Linux and Rust CodeQL were still running. Do not call the merge commit fully post-merge verified until those finish.
- Public PR [#599](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/599) is a new implementation/test slice on `security/document-workflow-lazy-dispatch-guard-20261209`, latest head `ba1cc77c5a5492cfbcfd610c04dff388e0f14cc9`. It introduces a lazy async document-workflow dispatch gate after local capability and task-graph preflight, with negative test proving a rejected plan does not invoke managed execution and positive test proving accepted dispatch occurs once. The sensitive receipt/source-order CI checker now requires the gate. Exact-head CI is in progress; no local Cargo run is claimed. This is one bounded issue #120 gap, not completion of the IPC matrix.
- Public PR [#597](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/597) remains on exact head `60f834686cffdcc05c01b254c8730ead852472e1`; its full observed exact-head workflows passed. It overlaps PR #592 only in the two lockfiles, and both patches update serde_json 1.0.154 to the identical 1.0.157 checksum. Its base was the pre-#592 main SHA; refresh/reconcile against merge SHA before integration and rerun exact-head checks after any branch update. Keep draft until then.
- Public #120 remains open. Model download remains fail-closed because artifact provenance/licence/size/store-path/free-space verification is unavailable; do not enable it to create a workflow demo. Remaining command-level denial/receipt coverage and device verification are still open.


### IPC integration continuation — 9 December 2026
- Public PR [#597](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/597) merged at `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a` after all observed exact-head workflows passed on `60f834686cffdcc05c01b254c8730ead852472e1`: Rust/core/native Windows/macOS/Linux, Rust lint, CodeQL, frontend build/audit, Android compile, SBOM, installer builds/size, IPC manifest parity, filesystem handle-race matrix and security watch. Unsigned preview installer workflow was skipped by policy. It adds source-grounded descriptions for five sensitive peer/device identity commands and a CI guard against generic audit boilerplate. This is an audit specificity improvement, not runtime authorization completion.
- PR [#598](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/598) was closed as a duplicate after its unique later updates were transferred into this canonical register PR #596. No implementation changes were discarded.
- Public PR [#599](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/599) was synchronized with the new main head after #597. Merge commit `fcb82d84029a509d972886c3319aa263e0d1bcf8` has first parent current main `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a` and preserves the original feature branch as second parent. The resulting PR diff against current main is limited to `apps/desktop/src-tauri/src/lib.rs` and `scripts/check_sensitive_command_receipts.py`; no stale-base changes are carried. Fresh exact-head CI has been triggered; no result claimed until completed.
- Current Public main has moved to `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a`. The #592 merge SHA `365ecf1...` had Rust core tests/lint, frontend build/audits, Rust dependency audit, SBOM and IPC parity green; platform native tests and Rust CodeQL were still in progress at the prior refresh. The new #597 merge creates a fresh main CI set; verify all exact-head checks before using main as release evidence.


### Public main post-#597 verification — 9 December 2026
- Current Public main: `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a`. Post-merge checks are running. At last refresh Rust core tests, Rust lint, React build, frontend dependency audit, workflow lint, JavaScript CodeQL, SBOM and IPC parity passed. Windows native tests and Rust dependency audit were in progress; Ubuntu/macOS native tests and Rust CodeQL were queued/in progress. Do not claim full main CI green until all applicable jobs complete.
- PR #599 current head: `fcb82d84029a509d972886c3319aa263e0d1bcf8`, synchronized with main through a two-parent merge commit; its feature diff against current main is limited to `lib.rs` and `check_sensitive_command_receipts.py`. Fresh exact-head UJANI CI, Rust lint/tests, platform native tests, Android compile, installer builds, CodeQL, SBOM and dependency audit are in progress/queued. No result claimed yet.


### Public #599 lint finding and correction — 9 December 2026
- First refreshed exact-head lint run on `fcb82d84029a509d972886c3319aa263e0d1bcf8` failed to compile the new async gate tests: `std::cell::Cell` is not Sync and the async dispatch future is required to be Send. The production helper's Send bounds were retained; weakening them would hide a real async-runtime constraint.
- Corrected the tests to use `AtomicBool` and `AtomicUsize` with sequentially consistent operations. Fix commit: `3eb95560882afcb178a6329e0ffeb4ab042dd5e2`. New exact-head CI is required; no test pass is claimed until the rerun completes.


### Public #599 second exact-head correction — 9 December 2026
- Commit `3eb95560882afcb178a6329e0ffeb4ab042dd5e2` replaces the async test's `Cell` counters with `AtomicBool` and `AtomicUsize`, retaining the Send bounds required by the Tauri async command runtime. The previous failure was a test-only Sync/Send compile error, not a policy-gate failure. Fresh exact-head workflow checks on this commit are queued/in progress; no pass is claimed yet.


## Implementation continuation — 9 December 2026 (19:18 IST)

### Public AI — document workflow dispatch safety
- Existing PR #599 branch `security/document-workflow-lazy-dispatch-guard-20261209` advanced to `0c925ee0b9ee1200a87e94f6e6df79e28f5c3dde`. Added `ensure_task_not_cancelled(&token)?` after task-graph planning and immediately before the lazy dispatch gate. Extended the source-order regression guard so future edits cannot move receipt reservation/managed dispatch ahead of the cancellation check. This is local-only; it adds no cloud, peer or remote execution.
- Exact-head workflows: SBOM, native IPC manifest parity and security-sensitive change watch passed; CodeQL, UJANI CI and installer audit were queued/in progress. Android arm64 APK first attempt failed while Gradle fetched Kotlin 2.3.21 artifacts because Maven Central returned HTTP 429. The failed Android job was re-run; do not classify the Android build as passing until the retry completes. This is an external repository rate-limit event, not a proven Rust/Kotlin source failure.
- PR #599 remains draft. No local Cargo run or physical-device verification is claimed.

### Public AI — issue #120 and dependency audit
- PR #597's command-specific peer/device audit specificity work is now reflected in current Public `main` at `0b6307ec8c9a80da4cabc4b501c31bd71ca4f02a`; current main Cargo.lock contains serde_json 1.0.157. The historical scheduled RustSec failure was against the older `f300f251...` main and serde_json 1.0.154; obtain a fresh audit against current main before claiming current-main CI verification.
- Issue #120 remains open. PR #599 adds one fixed document workflow guard only; PR #591 is the separate peer-command denial-before-handler change. Continue handler-specific behavioral tests and preserve separation between read, local mutation, native consent, external transfer and peer-preview operations.

### Enterprise integration status
- Enterprise PR #451 merged at `0a208447f121de7c785bde2bfe08471314944eb1` after all 13 observed exact-head checks passed, including PostgreSQL 16/17 isolation, HTTP adapter, CodeQL, RustSec and SBOM. It integrates a provider-neutral async tenant transaction boundary, not a production database service.
- Enterprise PR #453 new head `ccc43ad9e70b5fe9581c57b0ec8995e3d558a2f1` enforces the 15-minute maximum model inventory freshness ceiling and tests the exact boundary and widening rejection. Enterprise CI/HTTP adapter/SBOM passed; CodeQL/RustSec were still running at this update.
- Enterprise PR #455 was rebased after #451 merged; new head `a560245e7a7d88e1fa350e8f9a4ed49bfb6817d6`. It contains the authoritative OIDC membership resolver and restricted PostgreSQL pre-tenant lookup migration/tests. Exact-head CI was queued/in progress; old-head results do not verify this SHA.
- Existing Enterprise SQL migrations already implement transactional telemetry/admission and lease lifecycle operations with PostgreSQL concurrency tests. A deployed authenticated customer-hosted service adapter remains unfinished. Operator console remains read-only and labels demo records synthetic until service data exists.

### Cross-project compatibility
- Shared model/runtime inventory v2 and task-contract v1 remain unchanged in this run. No breaking shared schema/API changes were made. Public remains independently usable; Enterprise does not become a runtime dependency of Public.
- Remote execution, model downloads, autonomous firewall/containment actions and collective defence remain disabled unless the separately defined trust and dual-consent gates are proven.


## Follow-on integration update — 9 December 2026 (19:22 IST)

### Public AI — PR #599 strengthened cancellation gate
- PR #599 latest head is `30c21f297cfa2aa16e39dea8a5403d66b691fdc9`. The lazy document-workflow dispatch helper now receives the active cancellation token and checks it inside the gate before invoking the closure. A new async regression test proves that an already-cancelled token blocks dispatch even when the graph plan was accepted; the existing tests prove rejected plans never dispatch and accepted plans dispatch exactly once. The source-order checker now requires cancellation-before-rejection/dispatch ordering and the call site rechecks cancellation after graph planning.
- Exact-head CI for `30c21f...` is queued/in progress. The preceding head `0c925ee...` had an Android build attempt fail because Maven Central returned HTTP 429 for Kotlin 2.3.21 artifacts; the job was re-run, but no Android success is claimed until the latest head completes its Android workflow.
- This remains a local-only guard; no cloud, peer or remote dispatch was added. Issue #120 remains open.

### Enterprise integration
- Enterprise PR #455 merged as `c5ba8056d1aee7160c74d1fbcd72ec84fcf3ec8a` after all seven observed exact-head workflows passed on `a560245e7a7d88e1fa350e8f9a4ed49bfb6817d6`, including PostgreSQL/customer-hosted adapter, lease revocation, CodeQL, RustSec and SBOM. The result is a restricted pre-tenant membership lookup foundation, not a deployed customer OIDC service.
- Enterprise PR #453 was rebased onto the new mainline; new head `ad0ef205684d55ae341f2b48bd6b2d2593a4741d`. Its previous head had all checks pass, but the rebased head is queued for fresh verification. Do not reuse predecessor green checks.
- Enterprise main now points to `c5ba805...`. Its SQL migrations already cover telemetry/dual-consent/lease lifecycle foundations, while the real deployed Postgres runtime adapter and customer OIDC verifier remain incomplete.

## 10 December 2026 — late exact-head integration and duplicate audit

Snapshot: GitHub open-PR search returned 32 Public and 16 Enterprise open PRs after closing duplicate Public #590 (superseded by #602) and Enterprise #458 (superseded by #463). These are inventory counts, not merge-ready counts.

### Public exact-head evidence

- PR [#591](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/591), head `d56b372ecb3e4568f0f3475c5470b8348478fd36`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, filesystem handle-race regression, native IPC policy parity and security-sensitive change watch passed. Unsigned preview installers skipped by design. The branch is materially behind/diverged from the newer IPC candidate #600; do not merge both without reconciling overlapping `lib.rs`, checker, test and lockfile changes.
- PR [#600](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/600), head `61f6c66132111269cd422f0495fbcf07a943ad87`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, native IPC policy parity and security watch passed. It adds the explicit global dispatch gate and denial-before-handler regressions on a newer base. This is one global IPC layer only; issue #120 remains open for handler-specific capability, path scope, consent, receipt and alternate invocation-surface tests.
- PR [#602](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/602), head `d149aa6bd21b9bb3644e40c79adb1f12fee45ab8`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, native IPC policy parity and security watch passed. PDF decoding now has a bounded cancellation/deadline wrapper; unsupported isolation platforms are not advertised as available (Windows/macOS/Android unavailable; Linux remains unknown pending device evidence). PR #590 contains overlapping PDF capability/cancellation changes on an older branch; compare and preserve any unique changes before closing/superseding either PR.
- PR [#603](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/603), head `b30784035470f7b6ba8daf5f9ce7d3c9286ba224`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, IPC policy parity and security watch passed; unsigned preview installers skipped. It moves history listing/maintenance off runtime workers. Draft; integration and responsiveness/device evidence remain outstanding.
- PR [#604](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/604), head `033115412205651d6a8bf80618e08acc35b7068c`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit, IPC policy parity and security watch passed; unsigned preview installers skipped. Draft; retain independent review of ledger verification bounds and archive semantics.
- PR [#605](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/605), head `9a1a4b5f6d85a1d69f83bacfa292401558f31dd4`: UJANI CI, CodeQL, SBOM, installer-size audit and security watch passed; unsigned preview installers skipped. Adds source regression for content-free folder-import receipts. Android/IPC-parity workflows were not present in this run set; do not infer they ran.
- PR [#606](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/606), head `c2311f5d87e5653b68a7b9f3da70e128228d86ad`: UJANI CI, CodeQL, SBOM, installer-size audit, IPC policy parity and security watch passed; unsigned preview installers skipped. Draft; updater checks are explicitly user-initiated, but installed-app/network consent behavior still needs platform validation.
- PR [#607](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/607), head `6a9336decf9ec7ee56be61e704f3371c1a41e9c2`: UJANI CI, Android compatibility, CodeQL, SBOM, installer-size audit and security watch passed; unsigned preview installers skipped. Draft; symlink rejection needs platform-specific filesystem review and regression coverage.
- PR [#601](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/601), head `0806d51d6763080455d90cbda36f9502a58ace5f`: documentation refresh CI, CodeQL, SBOM, installer-size audit and security watch passed; unsigned preview installers skipped. This register addendum is recorded on that PR branch; it is not yet on Public main.


- Duplicate cleanup: Public PR [#590](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/590) was closed unmerged after a three-file patch comparison showed the same PDF capability/cancellation implementation as newer PR #602. #602 remains the sole PDF review candidate; this was not a code merge.

### Public integration risks and pending work

- #591 and #600 overlap in IPC dispatch and policy classification; #591 additionally carries other command-audit, receipt, history/search-cache and dependency-lock changes. Reconcile on current main; no blind merge or duplicate lockfile update.
- #590 and #602 overlap in PDF capability/cancellation guards. Confirm whether #602 contains every unique #590 change and compare current-base diffs before marking #590 superseded.
- #120 remains open. The command-by-command matrix and runtime denial-before-side-effect coverage are incomplete; static source-order tests are supplementary evidence only.
- #70 remains device/reliability blocked. No installed Windows/macOS/Linux PDF isolation, navigation, cancellation or freeze-recovery pass is claimed.
- No Public PR in this snapshot is declared merge-ready solely because hosted checks pass; independent review and current-base integration remain required.


### Public late follow-up — security-boundary corrections in progress

- PR [#607](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/607) was extended at `21f7fed4f1deda2ded06e28d32e05723fb088c25`: retain the early symlink metadata rejection and also open the SQLite cache with `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NOFOLLOW`, closing the final-path check/open race. A regression asserts the no-follow flag is part of the shared read-only open flags. This protects the final database path component; the app-data parent directory remains an OS-managed trust boundary. Exact-head CI has been triggered and is not yet verified.
- PR [#604](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/604) was extended at `e256459ec66c19b3524e73604996403b775c6db5`: replace `BufRead::lines()` plus post-allocation length checking with a bounded chunk reader that rejects an over-limit line before extending its buffer; parse the bounded bytes with `serde_json::from_slice`. Add exact-limit and over-limit reader regressions. The prior 64 MiB per-file cap bounded total file size, but the post-read line check did not enforce the intended ~16 KiB per-line allocation ceiling. Exact-head CI has been triggered and is not yet verified.

- PR [#607](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/607) received a CI-only resilience follow-up at `9927add47cc989006259efe38ea99523004c4e50`. The prior exact-head Android APK job failed after Rust compilation succeeded because Maven Central returned HTTP 429 while Gradle resolved Kotlin artifacts. The workflow now retries at most twice after the initial attempt, with bounded 20s/40s backoff and explicit matching only for 429/5xx/network-transient signatures; deterministic build errors still fail immediately. The new exact-head workflow run was not yet visible at first poll. Previous #607 Android failure remains recorded against predecessor `21f7fed4f1deda2ded06e28d32e05723fb088c25`, not the new head.

- Enterprise current-main readiness port [#465](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/465) has been opened as a draft, so the cross-project open-PR inventory is now 29 Public / 17 Enterprise. It is an Enterprise-only evidence-gate tool and does not create a Public runtime dependency.

- Enterprise draft PR [#466](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/466) ports the previously unmerged 0022/0023 migrations onto current main and adds ordered PostgreSQL CI/validator checks. It is a database-only Enterprise change; exact-head checks are queued. Cross-project open inventory is 29 Public / 18 Enterprise.

- Enterprise PRs #453 and #460 have now merged into current main (merge commits `36a7250b7a04459cf68b61ef8063eef82398f8b6` and `ecf3c407ea59fa922f999887dbaa54c6af00493e`). The new Enterprise #467 fresh-main anchor-timeout candidate is draft and pending CI; inventory is now 29 Public / 17 Enterprise open PRs.


### Current-main IPC and PDF integration

- Public PR [#600](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/600) merged at `e70e39cefb517718d8c67aa76a4cdf6799580d3e`. It adds denial-before-handler dispatch for unknown commands and untrusted windows/origins, and classifies user-owned local listings as scoped reads. This is the global first layer only; command-specific consent, path scope and receipts remain required and #120 remains open.
- PR [#602](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/602) shared `lib.rs` with #600, so it was not merged against the old base. Its PDF-specific changes have been ported to current-main draft PR [#608](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/608), head `29ec468b715ba7011511ec37cac89d2c7c86cb99`, preserving #600's IPC changes. #608 is awaiting exact-head CI; keep #602 open until #608 passes, then close #602 as superseded.
- Public open inventory is now 30; Enterprise open inventory is 17. Counts include documentation and draft PRs and are not merge-ready counts.

- PR #607 received one more test-strengthening commit `fb5125756ebf3c1cfd867d1eb00d18e979d68776`: the Unix symlink regression now directly attempts SQLite open with the shared `READ_ONLY | NOFOLLOW` flags and asserts that SQLite rejects the final-component symlink, in addition to the application metadata precheck. This validates the no-follow flag itself rather than only the early metadata branch. New exact-head CI had not appeared at first poll.


### Current-main local-state hardening integration

- Draft PR [#609](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/609), head `05b27798ac8523166abf794f48a488b3b7afd002`, ports the bounded receipt archive reader from #604 and SQLite `NOFOLLOW` cache open plus bounded Maven retry from #607 onto current main after #600 merged. It preserves #600's IPC gate and has not yet produced an exact-head workflow run at first poll. Keep #604/#607 open until #609 validates, then close them as superseded if no unique changes remain.
- Public open inventory is now 31; Enterprise remains 17.


### Local-state hardening predecessor check results

- Public PR #604 exact head `e256459ec66c19b3524e73604996403b775c6db5` completed UJANI CI, Linux/Windows/macOS native tests, Android compatibility, Rust lint/dependency audit, workflow lint, frontend build/audit, CodeQL, IPC parity, SBOM, security watch and installer-size audit successfully. It is still based on the older main snapshot and is superseded for current-main integration by #609.
- Public PR #607 predecessor head `21f7fed4f1deda2ded06e28d32e05723fb088c25` passed Android APK assembly after the Maven retry; its later cross-platform CI/CodeQL/installer jobs were cancelled while the current-main integration was being prepared. The strengthened no-follow test commit is carried forward to #609; no all-green claim is made for old #607.
- PR #609 is the current-main combined candidate for the receipt reader, SQLite NOFOLLOW guard/test and bounded Android Maven retry. Its exact-head CI is queued/pending.
- Current open inventory after Enterprise #462 was closed as superseded: 31 Public / 16 Enterprise.


### Current-main folder-import and updater privacy controls

- Draft PR [#610](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/610), head `666f86bc53f31c88f5e7d0bb4f5be551f5d37985`, combines the unique changes from #605/#606 on current main: content-free folder-import receipt ordering/privacy guard and manual-only updater metadata checks with separate explicit install action. It also maps updater/process plugin surfaces separately from the app IPC command registry. Exact-head CI was not yet visible at first poll.
- The updater path still lacks execution-receipt integration and signed-update device verification; #120 remains open. Keep #605/#606 open until #610 passes, then close them as superseded if no unique changes remain.
- Current open inventory: 32 Public / 13 Enterprise.

- PR #610 was extended to include the unique history-worker change from #603. Latest head is `0895fb779112a724d4c24705d8bdd99687666818`. It now combines: (1) folder-import receipt ordering and content-free metadata guard, (2) manual-only updater metadata network checks and explicit separate installation, with updater/process plugin permissions mapped, and (3) moving history listing/SQLite/keyring/migration/retention work to a blocking worker while preserving the metadata-only receipt inside that worker. Static checker/test integration preflight confirms all three guard sets and the receipt mapping are present. Exact-head CI has not yet been polled for this latest head.

- PR #610 latest head is `6ebe0b6cf3b9ab7a0bbce24447fa00ca98759713`. It now also includes the PDF-specific capability/cancellation changes from #608: unavailable on Android/Windows/macOS without verified isolation, Linux unknown pending device probes, and a 30-second cancellation/deadline wrapper with task token registered before decode. PDF source guard and tests were merged into the existing checker/test files. Exact-head workflows have restarted and are queued; no pass claimed yet. #603/#605/#606/#608 remain open until this integrated current-main head passes, then can be closed as superseded if all unique changes are preserved.

- PR #609's first Android APK run confirmed the bounded retry pattern was too narrow: Maven emitted `Received status code 429`, not `status code: 429`, so the retry did not trigger. Corrected the matcher at `9903a4cc888280c6e37c46089dd41c1218ab8ebd` to accept optional colon/whitespace and the actual Maven wording for 429/5xx, while keeping network-only matching. The new exact-head CI has not yet appeared; do not count the prior Android run as passed.


### Enterprise migration integration complete

- Enterprise PR #466 merged at `1d686bb0edf25c2091cbbf1e60258cc0b52b5119`, restoring ordered migrations 0022 and 0023 between 0021 and 0024 with PostgreSQL 16/17 CI and static ordering checks. Old PRs #447/#449 were closed unmerged as superseded. Enterprise open PR count is now 12; Public open PR count remains 32.

- Enterprise draft PR #468 ports the customer-lab evidence-manifest validator/tests/example and pilot-gate docs onto post-#466 current main, preserving the newly restored migration/audit sections. It supersedes the stale #465/#452/#464 candidates after exact-head validation; Enterprise open PR inventory is now 13 (Public 32).


### Current PR cleanup snapshot — 10 December 2026

- Open PR search after superseding the stale local-state/PDF branches #602–#608: **24 Public open PRs**. The unique changes are now consolidated into current-main draft candidates #609 (bounded archive/cache nofollow/Android retry) and #610 (folder receipt, updater, history worker, PDF boundaries). Both remain pending exact-head CI.
- Enterprise open PR search after superseding #452/#464/#465 and merging #466/#467: **10 Enterprise open PRs**. Current-main readiness candidate #468 remains pending exact-head CI.

- Enterprise PR #450 was closed unmerged as an exact duplicate of merged #467; full `consent_anchor.rs` comparison found only four redundant documentation lines. Enterprise open inventory is now 9 (Public remains 24).

- PR #610 latest head is now `17c8507e9a306aa2b80c68751c75125667259909`. In addition to the folder/updater/history/PDF boundaries, it ports the native IPC policy-map parser/tests and policy-class regression coverage from #591, plus AST-based duplicate literal-key detection and tests for the sensitive receipt checker. It also enforces the ordered `pull_ollama_model` preflight→consent→denial/cancellation→receipt reservation→Ollama pull→outcome receipt sequence. The #600 global dispatch gate remains the merged runtime first layer; no duplicate gate was reintroduced. Exact-head CI has restarted and is pending.

## Live engineering reconciliation — 10 December 2026 (afternoon)

**Public main at reconciliation:** `e70e39cefb517718d8c67aa76a4cdf6799580d3e` (merged IPC gate PR #600).

### Current implementation and exact-head evidence

- **PR #600 merged** at `e70e39cefb517718d8c67aa76a4cdf6799580d3e`. It installs the global untrusted-window/origin and peer-preview gate before native handler dispatch. It is only the first IPC layer; it does not replace per-handler authorization, consent, path scope or transfer checks.
- **PR #610** remains draft/open at head `17c8507e9a306aa2b80c68751c75125667259909`. Exact-head UJANI CI, native IPC policy parity, Android compatibility, CodeQL, installer-size audit, SBOM and security-sensitive change watch passed. Unsigned preview installer workflow was skipped by design. It ports folder-import content-free receipt checks, manual-only updater metadata checks, plugin invocation-surface inventory, history listing off runtime workers, PDF decode cancellation/deadline checks, sensitive policy classification and duplicate literal-key regression protection. The updater download/install/relaunch path is still not integrated with the local receipt ledger.
- **PR #609** remains draft/open at current head `0455efc4fc512a4d1c483fd0a00e94ec74071da1`. It ports bounded receipt-archive reads and symlink-resistant read-only search-cache opening, plus a bounded transient-only Android APK retry. The earlier head `9903a4cc888280c6e37c46089dd41c1218ab8ebd` failed two macOS read-only cache tests (383 passed, 2 failed): SQLite NOFOLLOW rejected paths reached through macOS's OS-managed `/var` parent alias. The current head canonicalizes the OS-managed parent directory while retaining SQLite NOFOLLOW on the final database component, and adds a parent-alias regression test. On the corrected head, SBOM and security watch passed; Android, CodeQL, installer audit and main CI were still running/queued at this snapshot. Do not merge until every required exact-head workflow passes.
- **PR #591** remains open on an older base. Its unique command-policy, receipt-order and duplicate-key checks have been ported into #610; the Android transient retry is in #609. The global denial-before-dispatch runtime gate is now in merged #600. Reconcile/close #591 only after the current-main ports are fully verified; do not merge its stale branch.
- **PR #608** and earlier split PRs **#604–#607** were closed unmerged after their unique changes were ported to #609/#610. Their old CI results are not evidence for the current-main ports.

### Issue #120 and remaining P0/P1 work

Issue #120 is **not complete**. Current progress improves global dispatch gating and static/negative regression coverage, but the remaining handler-by-handler audit must still verify each sensitive command's caller identity, native capability, consent scope, path/resource bounds, denial-before-side-effect order, cancellation, receipt reservation and outcome persistence. Continue with model lifecycle, history/settings, folder import/export, filesystem search, updater/plugin surfaces and all network/cloud commands. Static source guards are not a substitute for runtime behavioral coverage.

### Current state and next execution order

- Current GitHub search snapshot: **23 open Public PRs**. This count is not a merge-ready count.
- Next: finish exact-head CI for #609; fix any macOS/Windows/Linux or Android regression before proceeding. Review #610 for behavioral coverage and receipt gaps. Reconcile #591 only after those ports are verified. Continue #120 command-family audit and add negative tests for denial before side effects.
- Keep unsigned preview installers skipped unless signing prerequisites are deliberately configured. No signed release, installed-device test, physical-device verification or release readiness is claimed.


### CI follow-up after register branch creation

- Public #609 current head remains `0455efc4fc512a4d1c483fd0a00e94ec74071da1`: Android compatibility and SBOM passed; security watch passed; CodeQL was still running; the main cross-platform CI and installer-size audit were queued. The earlier macOS failure occurred on the superseded `9903a4c...` head; do not treat the corrected head as green until its macOS native job completes.
- Public #610 remains exact-head green at `17c8507e9a306aa2b80c68751c75125667259909`; unsigned preview installer workflow skipped by design.


### Additional receipt-ledger hardening — current PR #609 head

- Commit `10ce71092a9ec23086af007b71f46c4d4623e200` rejects negative `receipt_checkpoint.archived_entries` before iterating retained rows and adds a regression proving a negative checkpoint fails closed without returning a negative entry count.
- The preceding #609 head's Android, SBOM, CodeQL, security watch and Ubuntu native checks passed; macOS/Windows native tests and installer-size audit were still running/queued. This new commit resets exact-head CI; no green status is carried forward.
- Separate P1 review remains: aggregate archive-index/file-count and total archive-retention bounds over the ledger's lifetime have not yet been established. Do not infer that per-file 64 MiB and per-line bounds cap the total archive corpus.


### Archive writer/verifier bound alignment — Public #609

- Commit `17008aa47eaffd683a16fee3e77b243130af8a0f` caps the number of receipts in one archive batch using the maximum accepted JSONL line size, ensuring the writer's worst-case output remains at or below the verifier's 64 MiB per-file bound.
- The same constant now controls archive-file verification, and a regression checks the computed maximum and the next-record overflow boundary.
- This fixes a theoretical mismatch where the archive writer could batch 5,000 maximum-size receipts into a file larger than the verifier would accept. The exact-head CI has reset; do not inherit results from prior #609 commits.
- Lifetime archive-index/file-count and total archive storage remain unbounded pending a retention policy; no old audit records are deleted or pruned by this change.


### Latest exact-head status — Public #609

- Current code head: `17008aa47eaffd683a16fee3e77b243130af8a0f`. Security-sensitive change watch passed; Android compatibility and installer-size audit were running; CodeQL was running; UJANI CI and SBOM were queued; unsigned preview installers were skipped by design.
- These checks are on the current head; earlier successful checks from `0455efc...` are not carried forward. The new receipt checkpoint and archive-batch changes require their own exact-head verification.


### Additional #120 cancellation fix — Public #610

- Commit `b5fd7d4597420aa706a3b32ab63aac52bd94c54f` changes `find_local_files` to await the native folder picker through the shared cancellation-aware helper. Previously it awaited the blocking picker task directly and could leave the IPC task pending after cancellation until the user dismissed the picker.
- Commits `86409b8655910f11fa4c7cf5f63c398561525f25` and `c1fd842ae1fbda62fb1e9df28454d9ecdfb39a06` add a source-order guard and regression proving the local-search command uses the cancellation-aware waiter.
- This closes one selected-folder cancellation gap only; exact-head CI for #610 must rerun, and runtime/device behavior remains unverified.


### Public exact-head CI snapshot — 10 December, later poll

- #610 head `c1fd842ae1fbda62fb1e9df28454d9ecdfb39a06`: native IPC policy-manifest parity and SBOM passed; Android compatibility and CodeQL were in progress; UJANI CI, filesystem handle-race regression, installer-size audit and security watch were queued. Unsigned preview installers were skipped by design.
- #609 head `17008aa47eaffd683a16fee3e77b243130af8a0f`: Android compatibility, SBOM and security watch passed; CodeQL and installer-size audit were in progress; UJANI CI was queued. Exact-head macOS and Windows native jobs had not completed yet.
- No Public code PR was merged in this continuation. Do not mark #609 or #610 ready until all exact-head workflows pass and the remaining review items are resolved.


### Duplicate register-branch cleanup — 10 December 2026

- PR #588 was closed unmerged after its unique deduplication/regression note was ported verbatim to `docs/audits/2026-12-07-dedup-regression-reconciliation.md` on this branch.
- PR #601 was closed unmerged after its full 9 December late-run evidence section was preserved ahead of this newer 10 December reconciliation.
- PR #596 remains open pending exact-head CI on #609/#610. Its code and test deltas (folder-import receipt privacy, history/cache boundary tests, policy specificity, cloud preflight outcome receipts, model-pull order and updater controls) have been checked against the current-main ports in #609/#610; keep #596 as a fallback until both ports pass.
- PR #591 likewise remains open until #609/#610 pass. Its Android transient retry is in #609; policy classification, model-pull order, duplicate-key guard and related tests are in #610; the global peer-preview dispatch gate is in merged #600.


## Public #609 archive-batch test correction — 10 December 2026

- Exact-head Ubuntu native tests on `17008aa47eaffd683a16fee3e77b243130af8a0f` ran 389 tests successfully and failed one stale assertion that expected 4,900 rows in one archive file. The new worst-case file-size cap intentionally limits a single archive batch to 3,971 records.
- Commit `330195a6854ba8cd3d7df2ff7b913759f799c29e` updates the test to derive the expected archived batch from `min(ARCHIVE_TRIGGER - KEEP_AFTER_ARCHIVE, MAX_ARCHIVE_RECEIPTS_PER_FILE)` and verifies the retained count accordingly. This is a test expectation correction, not a relaxation of the archive size guard.
- Current #609 head is `330195a...`; exact-head CI has reset and must rerun. Do not treat the previous 389/1 result as green or merge until Linux, macOS, Windows, installer-size, CodeQL, SBOM, Android and security-watch workflows pass.


## Latest repository snapshot — 10 December 2026, afternoon

**Public main:** `6df725d371b7912b61bd89a40d10cd8216bace1b`.

- Current open-PR search: **21 open** (5 draft, 16 non-draft). This is not a merge-ready count.
- PR #610 head `c1fd842ae1fbda62fb1e9df28454d9ecdfb39a06`: IPC policy parity, SBOM, Android compatibility, CodeQL, filesystem handle-race tests and security watch passed; cross-platform native CI and installer-size audit remained in progress. Unsigned preview installers skipped by design.
- PR #609 head `330195a6854ba8cd3d7df2ff7b913759f799c29e`: SBOM and security watch passed; Android and CodeQL were in progress; native CI and installer-size audit queued. The previous Ubuntu run had 389 passing tests and one stale archive-batch expectation; the test was corrected on this head and needs fresh Linux/macOS/Windows verification.
- PRs #596 and #591 remain open as fallback branches until the current-main ports #609/#610 pass exact-head CI and integration review. Their unique code/test changes have been reconciled into the current ports; close them only after successful verification.
- Issue #120 remains incomplete: the full handler-by-handler authorization/consent/scope/receipt audit, runtime denial-before-side-effect tests and updater receipt integration are still pending. No installed-device, signed-release or human verification is claimed.


## Engineering reconciliation — 11 December 2026, morning IST

**Current default-branch baselines**
- Public AI main: `621e124c3b7e198986da5db99bf4591462e06882`.
- Enterprise AI main: `7ce04bde08a1a0c516abbf7203bde51a72256fb0`.
- No default-branch merge or release was made in this batch.

### Public AI — issue #120

- Draft [PR #615](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/615) adds a distinct trusted local task operation `file.import.selected`. The ability to analyse caller-supplied text (`file.analyze_text`) is not treated as authority to read a user-selected folder.
- Both operations are checked before the native folder picker and are rechecked from a fresh capability snapshot immediately before traversal.
- The selected-folder workflow is executed inside the managed-task/receipt path so durable receipt capacity is reserved before the picker and filesystem read. Receipt input fields remain free of selected paths, filenames and document bytes.
- Added source-order checks and regression fixtures for the pre-picker and post-picker denial boundaries. The first CI run exposed a generic-Rust-function parser limitation in the checker; the parser was corrected. The exact-head IPC policy/manifest check passed on the preceding PR head; the current branch head has a fresh CI run pending. Do not label the full PR CI-verified until all required checks finish.
- PR #610 remains a separate draft based on older main. It contains additional history-worker, manual-updater and plugin-permission work. #615 is a narrow fresh-main hardening slice for the selected-folder authorization/receipt-before-read gap; coordinate the overlapping folder-import code before any merge. Do not close or merge either branch based on stale-head checks.
- Issue #120 remains open. Full handler-by-handler authorization, all runtime denial-before-side-effect paths, updater receipt integration, renderer/runtime invocation tests and installed-device evidence remain incomplete.

### Enterprise AI — control plane

- Draft [PR #476](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/476) adds a composition regression across the async HTTP overview router and `TenantOverviewHttpService`: verified session → request-time bounded principal → tenant transaction → overview load → audit append → commit → HTTP 200. The test asserts `load → audit → commit` before the response.
- The first exact-head run failed only the formatting check for the new test; formatting was corrected. Fresh exact-head CI, PostgreSQL 16/17, CodeQL, SBOM and dependency checks are pending on the corrected head.
- Draft [PR #475](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/475) adds exact-boundary and 1 ms-over-boundary future-clock-skew tests for model-inventory v2 preflight. All recorded exact-head CI, PostgreSQL 16/17, CodeQL, RustSec, SBOM and security-watch checks passed; it remains unmerged and draft pending review.
- The repository has tenant-RLS and runtime-role migrations, a narrow OIDC membership resolver, idempotent database audit append and PostgreSQL 16/17 security tests. These are foundations, not a deployed service.
- Issue #90 remains open. A concrete Rust PostgreSQL pool/transaction/repository/audit adapter, configured OIDC/JWKS verifier, deployable HTTPS host/cookie issuance, production key-provider and independent anti-rollback anchor, and customer deployment/restore evidence are still absent or externally dependent. Remote execution and lease dispatch remain disabled.

### Verification and release status

- A green check on an earlier commit is not reused for a later head. PR #615 and #476 remain draft while their corrected exact-head workflows run.
- No physical-device, customer deployment, production OIDC, real PostgreSQL adapter, signed-release or human testing is claimed.
- Neither product is release-ready; the agreed human-testing gate remains both products independently reaching at least 7/10 with the required evidence.


### Exact-head regression correction — 11 December 2026, 13:55 IST

- Public PR #615 is now at `db74070ff1bf086a38362abced6c076347572fc3`.
- The first exact-head CI run exposed two stale unit-test fixtures that still modelled the former generic folder capability gate. Those fixtures were updated to require the dedicated `file.import.selected` and `file.analyze_text` operations, receipt-context creation, managed-runner admission before picker invocation, and the fresh post-picker gate.
- The next CI run passed the updated 92-test Python security-map suite and its source-wiring checks, but failed the sensitive-receipt source-order guard because it still expected the old picker-token name and pre-managed-runner sequence. The guard has now been updated to assert the actual new order: validate input → register task → capability checks → bounded local runtime probe → receipt context → managed runner/receipt reservation → native picker → fresh capability snapshot → lazy read preflight → traversal.
- This guard update does not weaken the required checks; it binds the static assertion to the current implementation and still requires the dedicated operation and analysis operation before picker and traversal.
- Fresh workflows have started on `db74070ff1bf086a38362abced6c076347572fc3`; the complete exact-head result is pending. Do not treat the predecessor failure as resolved until the current run passes.
- Native IPC command count remains 45 default commands plus 7 peer-preview-only commands; `file.import.selected` is a trusted internal task operation, not a new IPC command.


### 2026-12-11 model-aware receipt-first folder import refinement

- Ported the useful model-aware capability-snapshot refinement from stale PR #593 into current-main PR #615, while preserving PR #615's stronger receipt-before-picker/read ordering.
- Analysis-only folder import uses the bounded OS-only capability snapshot and does not probe Ollama. A model-backed request obtains the full runtime snapshot only inside the managed runner, after capacity admission and durable receipt reservation.
- Ollama availability is derived from the same snapshot rather than a second health request. Missing, duplicate or non-Available evidence disables summarization; a requested available model requires the separate `document.summarize` operation before the picker.
- The same model-aware snapshot is refreshed after picker selection, and the dedicated `file.import.selected` plus `file.analyze_text` operations are rechecked before the lazy read callback.
- Static guards now cover the OS-only vs model-aware branch, repeated preflight order, receipt-before-runtime-probe, and fresh post-picker gate. Exact-head CI is pending on the new PR head; no runtime IPC or physical-device verification is claimed.


### Exact-head CI snapshot — PR #615, 11 December 2026

- Head: `9730a5f15c7d1bc0b4bc44b86b383d5d0207647a`; base remains Public main `621e124c3b7e198986da5db99bf4591462e06882`.
- Exact-head Native IPC policy/manifest parity passed, including the sensitive-handler source-order guard. Android compatibility and SBOM were running; full Rust/React CI, CodeQL, installer, cross-platform native and handle-race workflows remained queued/in progress at this snapshot.
- PR remains draft and unmerged. The full exact-head CI gate has not yet passed; issue #120 remains open.


## 2026-12-11 — issue #120 IPC guard parser hardening

- On the selected-folder import branch, replaced the IPC boundary checker's ad-hoc function-body slicing (which stopped at the first column-zero closing brace and could be confused by comments/string literals) with the shared syntax-aware `rust_function_body` extractor already used by the native security-map checker.
- The checker now uses balanced delimiters after masking Rust comments, ordinary/raw strings and character literals; its source-order rules therefore inspect the actual function body rather than a truncated nested block or commented-out declaration.
- Added regression tests for nested blocks, unmatched brace characters in comments, braces inside strings/character literals, and a fake function declaration in a comment.
- The shared parser is still a lightweight source-analysis utility, not a Rust compiler, runtime authorization proof or substitute for handler-level negative tests.
- Latest code head before this register update: `411e98b1a7bee3311eaa674f029800b492121e31`. The exact-head IPC policy/manifest parity workflow and full CI were queued/in progress at the last check; no pass is claimed until they complete.
- Draft PR #615 remains open; issue #120 remains open. Continue full command-by-command capability, consent, scope, receipt, cancellation and denial-before-side-effect review, including peer-preview conditional commands.



### 2026-12-11 — folder-import guard false-positive hardening

- Updated the selected-folder static guard to associate each required capability string with an actual live `require_local_operation(...)` call, using masked-code call locations and the original source slice for that call's arguments. A capability name appearing only in a comment can no longer satisfy the pre-picker policy check.
- Added a regression fixture that removes the live analysis guard and leaves only a commented-out imitation; the guard must reject it.
- This strengthens source-level integration evidence only. Exact-head CI for the latest PR #615 commit is pending; no local Python/Rust test execution, runtime IPC authorization proof, or installed-device result is claimed.


## Engineering reconciliation — 12 December 2026

**Live baselines**
- Public `main`: `621e124c3b7e198986da5db99bf4591462e06882`.
- Enterprise `main`: `c2f075716d46d388970195414e1c3746f6c2536e`.
- Public PR #615 branch head after this run's checker correction: `499c41015e0a52e18ade5280f3c5563b2d7e1df5`.

**Public issue #120 / PR #615**
- PR #615 adds a dedicated selected-folder import capability and keeps analysis-only import independent of Ollama. The pre-picker and post-picker capability checks remain in the handler; model-aware discovery is performed only after managed-task receipt reservation when a model is requested.
- The 11 December exact-head CI failure was isolated to `scripts/check_sensitive_command_receipts.py`: the checker compared a single-line source marker against a correctly formatted multi-line Rust call. The checker now normalises whitespace for source-marker matching while preserving strict marker ordering; a follow-up corrected the regex to use Python's whitespace class (`\\s`) rather than a literal backslash sequence. This changes static-guard formatting tolerance, not runtime authorization.
- New exact-head workflow runs on `499c41015e0a52e18ade5280f3c5563b2d7e1df5` had not yet appeared in the GitHub Actions run listing at the time of this update; earlier runs on intermediate heads are not accepted as verification. Native IPC manifest parity and security-sensitive change watch passed; CI, CodeQL, Android compatibility, filesystem race tests, SBOM and installer audit were still in progress. Do not mark PR #615 verified or merge it until all required checks finish.
- Public main SHA `621e124c3b7e198986da5db99bf4591462e06882` had Rust lint, frontend build, Rust core tests, Linux and Windows native tests, frontend/Rust dependency audits and CodeQL pass; the macOS native job was cancelled, so complete cross-platform verification is not green.

**Cross-repository / Enterprise corrections**
- Shared task-contract v1 and model/runtime inventory v2 schema blobs remain identical. Enterprise has authenticated v2 intake/preflight code and migration 0014, but production transactional acceptance, durable replay integration and live operator projection remain unverified.
- Enterprise current main `c2f075716d46d388970195414e1c3746f6c2536e` passed its policy tests on Linux, Windows and macOS, PostgreSQL 16/17 tenant-isolation workflows, CodeQL, SBOM and Rust dependency audit.
- Enterprise issues #90, #353 and #356 remain open for the deployable authenticated host, production tenant database identity composition and independent consent anti-rollback provider. Remote execution remains disabled.
- A corresponding live Enterprise backlog correction is proposed in PR [#477](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/477).


## 2026-12-12 — Public issue #120 local-search cancellation integration

- Continued the selected-folder security work on draft PR #615 from current main. Ported the cancellation-aware native folder-picker waiter from the older #610 branch into `local_search::find_local_files`, avoiding a separate stale-branch dependency.
- The source-order guard now requires task registration, selected-folder capability preflight, native picker, cancellation-aware wait, cancellation check, a fresh post-picker capability snapshot, and a second preflight before directory traversal.
- Implementation commits: `f79e9712ef4e5f50a05ba27a2016fbe1bd2ac991` and `959405419b9e946556c84cfa9bde6dfa31cdeae2`.
- On the latter exact head, Native IPC policy-manifest parity, SBOM and security-sensitive change watch passed; full CI, CodeQL, Android, filesystem handle-race and installer-size checks were in progress. Exact-head verification restarts after this register update.
- This remains a static source-order guard plus automated build/test work, not installed Tauri runtime or OS picker evidence. Issue #120 remains open for the full command-level authorization/consent/receipt matrix, alternate IPC paths and updater receipt integration.


## 2026-12-12 — Public updater and #120 hardening

- Draft PR #615 now carries the manual-only updater change already present on the older #610 branch, plus the stronger source guard and plugin-surface mapping from #610 in `scripts/check_native_command_security_map.py`, `scripts/test_native_command_security_map.py` and `docs/native-command-security-map.json`. CI verifies the single explicit user-action event, absence of a startup request, separate install action, and capability-file permission mappings. The temporary duplicate standalone test was removed.
- The updater installation path still calls the frontend updater plugin directly. A native pre-mutation receipt reservation and metadata-only outcome receipt for install/relaunch have not been implemented; do not count this as updater receipt closure.
- Public issue #120 remains open. The exact-head #615 automated run must pass after this addition; Android runner dependency resolution previously failed because Maven Central returned HTTP 429, and that job was retried. Installed-device behavior and full command-by-command denial-before-side-effect coverage remain outstanding.
- Live baseline correction for this reconciliation: Public `main` is `621e124c3b7e198986da5db99bf4591462e06882`; Enterprise `main` is `e45f7816e6780492ac6147f8ae0df13d054e4a8c`. Earlier entries referencing Public `6df725d...` or Enterprise `c2f0757...` describe older snapshots, not today's live heads.


## 2026-12-12 — #610/#615 reconciliation: unique Public changes ported

- Reviewed older draft PR #610 against current-main draft PR #615. Ported the manual-only updater behavior and its stronger plugin-surface source guard/mapping into #615; no duplicate app IPC command was introduced.
- Ported the unique history-listing offload from #610: `list_task_history` now delegates SQLite/keyring/migration/retention work to a blocking worker while retaining metadata-only receipt reservation inside that worker.
- Ported AST-based duplicate-literal-key detection into `scripts/check_sensitive_command_receipts.py` and added `scripts/test_sensitive_command_receipts.py` so duplicate policy keys cannot be silently overwritten.
- Updated `scripts/check_native_command_security_map.py` and its tests to require the history worker/receipt boundary. These checks are static guards; platform runtime and crash-atomicity evidence remain outstanding.
- #615 now includes these unique changes plus the fresh-main selected-folder cancellation/capability/receipt hardening. #610 remains open as a stale-base comparison source until the fresh #615 exact-head CI completes and all remaining unique diffs are reconciled; do not merge both branches.
- Public issue #120 remains open for the full per-command authorization/consent/receipt matrix, updater install/relaunch receipt boundary, alternate IPC paths and installed-device verification.


### 2026-12-12 — PDF and local-search cancellation source guards

- Extended `scripts/check_native_command_security_map.py` and its tests to require the local-search picker waiter to be cancellation-aware and to require the PDF decoder to run through the registered task token plus the 30-second bounded cancellation/deadline wrapper.
- These checks guard existing source behavior; they do not prove cancellation of an OS-level picker/decoder operation on installed devices.


## Live evidence addendum — 13 December 2026

This addendum supersedes older status snapshots where they conflict. It records source and workflow evidence inspected on 13 December; it does not claim end-to-end or device verification.

### Public AI — cancellation-aware bounded file reads

- PR [#620](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/620) was reviewed and merged after all eight applicable exact-head workflows passed on `bc43cf38458b5e366fc43f6f75a16099126970f1`; the unsigned preview-installer workflow was skipped by policy.
- Merge commit: `8049197557e5e0ea23995c8c553565735146d605` on `main`.
- Change: selected-folder text/PDF reads use bounded 64 KiB chunks and check the cancellation token between reads; existing opened-handle identity, symlink/reparse-point and byte-limit checks remain in place. Tests cover cancellation between chunks, pre-cancelled input and byte overflow.
- Boundary: an already-blocked OS filesystem read cannot be portably interrupted. This change stops subsequent reads after cancellation; it does not promise to interrupt a blocked kernel or network-filesystem syscall.
- Post-merge `push` workflows for the merge commit were queued when inspected. The PR-head checks do not substitute for those post-merge main checks; update this entry after they complete.

### Public AI — native IPC audit remains open

- Issue [#120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) remains open. PR #618's global trusted-window/origin denial matrix and PR #620's bounded-read cancellation do not complete command-specific capability/consent enforcement, alternate invocation coverage or complete side-effect receipt wiring.
- The live main source still documents the global IPC gate as a first layer only; command-specific consent, path scoping and capability checks remain handler responsibilities. Do not interpret policy-class mapping as authorization proof.

### Enterprise AI — production composition remains blocked, not implemented

- Main inspected: `0e269e62e84e7670b8db8a3d0fd02462194d602f`. Its latest automated main checks were previously recorded as passing: Enterprise CI, CodeQL, SBOM and Rust dependency audit; no new Enterprise production adapter or deployment was created in this cycle.
- Issue [#90](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/issues/90) remains open. The control-plane crate exposes provider-neutral principal-verification and tenant-transaction ports, but its Cargo manifest has Axum/Tokio and no PostgreSQL driver/pool or OIDC/JWKS client. The crate documentation explicitly says it is not a production composition root.
- Production service composition still requires a customer-selected OIDC issuer/client configuration, authoritative tenant membership source, PostgreSQL pool/transaction adapter, durable audit sink, independently administered monotonic anchor, protected production key provider and customer deployment/TLS/recovery evidence. Keep remote execution, worker dispatch and Collective Defence disabled.
- The operator console remains a read-only preview. It starts disconnected, uses synthetic data only after an explicit demo action, and labels the demo data as synthetic. PR #479's filter/pagination refresh preservation is merged; it is not a live fleet service.

### Current repository/PR reconciliation snapshot

- Public main at merge: `8049197557e5e0ea23995c8c553565735146d605`; post-merge push CI, SBOM and CodeQL were queued at inspection.
- Enterprise main: `0e269e62e84e7670b8db8a3d0fd02462194d602f`.
- Public open PRs included #619 (stale-base draft register update), #616 (setup-node dependency update on an older base), #614/#610 (stale documentation/security branches), #593/#591/#589 and older dependency PRs on historical bases. Rebase/review against current main before considering merge; do not merge stale branches wholesale.
- Enterprise open PRs included #480/#474/#472 (draft register/backlog updates on older bases), #440 (stale operational-readiness branch), #434 (older integration docs) and #399 (AES-GCM dependency update on an older base). Reconcile each against current main and exact dependency/advisory evidence before action.
- GitHub Dependabot alert endpoints were not available through the connected repository fetch interface during this inspection. This is an access/tool limitation, not evidence that either repository has zero alerts. The visible branch/PR lists are not a complete dependency-alert audit.

### Verification and release status

- PR #620 exact-head automated workflows passed; post-merge main workflows were queued at inspection.
- No local Rust formatting, build or tests were run in this environment. No installed-device, production IdP, PostgreSQL deployment, key custody, anti-rollback provider or recovery drill was run.
- Neither product is release-ready. Keep the human-testing gate closed until both independently score at least 7/10 and the required non-testing engineering evidence supports that score.


## Evening engineering reconciliation — 13 December 2026

This entry supplements the earlier 13 December snapshot with the later live repository state. It does not replace or promote any pending evidence to verified status.

### Exact repository baselines
- Public `main`: `8049197557e5e0ea23995c8c553565735146d605`.
- Enterprise `main`: `4496efea2ef2cf932e85302bf4208a124e6ad649`.
- Public post-merge main CI, CodeQL and SBOM workflows passed on its current main SHA.
- Enterprise post-merge CI, CodeQL, SBOM, Rust dependency audit and customer-hosted HTTP adapter workflows passed on its current main SHA.

### Public updater receipt hardening
- Draft PR [#624](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/624) now contains commit `bb5e784cc4e4305413073ac6249d190ed960a36e`.
- The reservation TTL validator rejects negative, future and expired timestamps, including wall-clock rollback cases; regression tests cover the live boundary and invalid timestamp classes.
- Exact-head CI, CodeQL, Android compatibility and SBOM were still running at the time of this entry. Security-sensitive change watch and native IPC manifest parity had passed; unsigned preview installers were skipped by policy. Do not transfer earlier-head checks to this commit.
- The existing updater plugin permission remains a separate frontend invocation surface. Receipt reservation is not yet an unavoidable native installation boundary. PR #624 remains draft and unmerged.

### Enterprise identity configuration hardening
- Draft PR [#484](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/484) now contains commit `4b2f5474bb42e72960e60d6cc6eceabac6462419`.
- Added a regression proving Unicode whitespace-only OIDC audiences are rejected by the existing trimmed-audience validation. This is configuration validation, not an OIDC/JWKS implementation.
- Exact-head Enterprise CI, CodeQL, Rust dependency audit, SBOM and customer-hosted adapter checks were running; security-sensitive change watch passed.
- Draft PR [#485](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/485) remains at `f09d15599c13c44c847f2f93b2fa63e8dbb08e3c`; its observed CI, CodeQL, SBOM, Rust dependency audit and security watch checks passed. It is structural evidence-manifest validation only.

### Open production boundaries
- Public issue #120 remains open: complete command-specific runtime authorization, all alternate IPC paths, updater native lifecycle enforcement, crash/restart receipt recovery and full end-to-end side-effect receipt coverage.
- Enterprise issues #90/#353 remain open: production OIDC/JWKS adapter, durable membership and PostgreSQL composition, protected key custody, external anti-rollback, deployment and recovery evidence.
- Enterprise model-inventory v2 intake authenticates and preflights signed requests but explicitly does not consume durable replay state or persist inventory. Host-side atomic tenant/key/owner/admin/replay validation, persistence and audit remain uncomposed.
- Shared task-contract and model-inventory schemas remain separate product copies; schema parity is not authenticated transport or end-to-end execution interoperability.
- Remote worker execution and Collective Defence remain disabled.

### Dependency and device verification limitations
- The connected GitHub fetch interface rejected the Dependabot alerts endpoint. No zero-alert claim is made; dependency alerts remain unverified beyond the exact-head Rust/Node dependency audit workflows reported above.
- No local Rust/TypeScript test suite, physical-device package installation, production IdP, production PostgreSQL, KMS/HSM, external rollback anchor or deployment recovery drill was run in this session.


### Follow-up correction — updater reservation clock rollback (13 December 2026)
- Public PR #624 received commit `abb937193b75e0bfecb543096a5fa3b1a6521a64` after review of the complete receipt path found that the command's early preflight still used saturating subtraction even though the shared transactional append validator rejected future timestamps.
- The command preflight now calls the same `reservation_is_live` predicate as the immediate SQLite transaction, so future/negative/expired reservation timestamps are rejected consistently before receipt construction and again at append.
- The existing regression `updater_reservation_expiry_rejects_future_and_expired_timestamps` covers future, negative, expired and exact-TTL boundary cases.
- Exact new-head workflows had started but were not yet complete at register update time: CI, CodeQL, Android compatibility, IPC parity, SBOM and installer-size audit were pending/running; security-sensitive change watch passed; unsigned preview installers skipped by policy. Earlier `bb5e784...` green results do not apply to `abb9371...`.
- PR #624 remains draft/unmerged and has no submitted review. The Tauri updater plugin remains a separate frontend invocation surface; native-only install enforcement and interrupted-process receipt recovery remain open.


## Engineering reconciliation — 14 December 2026

### Live baselines and workflow evidence
- Public `main`: `8049197557e5e0ea23995c8c553565735146d605`. Its latest scheduled CI completed successfully across Rust core, TypeScript build, lint, Windows/macOS/Linux native tests, frontend and Rust dependency audits, and workflow lint. Scheduled CodeQL and parser-fuzz smoke also passed.
- Enterprise `main`: `4496efea2ef2cf932e85302bf4208a124e6ad649`. Its latest scheduled CI passed policy tests on Ubuntu/Windows/macOS and PostgreSQL tenant-isolation tests on PostgreSQL 16 and 17; scheduled CodeQL and RustSec audit passed.
- Passing dependency-audit workflows do not establish a clean advisory graph: documented RustSec warnings remain in issues #542 and #414. The Dependabot alert endpoint is still unavailable through the connected GitHub interface; no zero-alert claim is made.

### Public updater — native-only boundary implementation in draft PR #624
- PR [#624](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/624) branch `fix/updater-install-receipt-boundary-20261213` now contains a native-only updater façade. The frontend no longer imports `@tauri-apps/plugin-updater`; it invokes `check_signed_update` and `install_signed_update`.
- Desktop updater capability permissions are now empty. Tauri's `updater:default` grant had exposed check, download, install and download-and-install plugin commands directly to the frontend; those commands are no longer granted by the capability.
- Native install rechecks the exact version shown in the UI, requires native Yes/No confirmation, generates an OS-random operation ID, reserves receipt capacity before package download, applies a bounded package timeout, and appends a bounded outcome receipt on normal return. Receipt reservation helpers are no longer exposed as frontend IPC commands.
- The native updater API is Tauri `UpdaterExt`; the signed package verification remains delegated to the Tauri updater implementation. The frontend dependency `@tauri-apps/plugin-updater` remains in the package manifest pending generated-lockfile cleanup; it is no longer imported by the UI.
- New implementation commits on the PR branch: `39725b59120e4535b2b51f15e08c51ac4ea91ceb` (native updater IPC), `90be8eb63a363e4f2f709d2098f33abb3dc2ec62` (frontend native commands), `a754c88b9ae03a19bb511a50d6484e039114db71` (empty frontend updater permissions), `805a65bede748f5f6cf685fcec914d078606524a` (IPC policy/handler registration), `1fef12a32bd0d56e7ab0780357946f24e3576e62` and `e6b0b66a0ee15cc1b37660d36647c426adc9c51f` (static boundary guards), `1b2500fbd7ad3c60ffd6118d5fcbce3885338e1d` (regression tests), `ebaa92d88fbe46572aa5c1241eed49c7fc32666e` (security map), and `52247083a40112901a434d214ee2dc84d9671b48` (IPC inventory).
- At the latest inspection, PR #624 head was `52247083a40112901a434d214ee2dc84d9671b48`; security-change watch passed, unsigned preview installers were skipped by policy, and CI, CodeQL, Android compatibility, IPC parity, SBOM and installer-size checks were still pending/running. Do not transfer the previous head's green checks to this new head. The PR remains draft, open and unmerged, with no submitted review.
- Windows updater installation launches the installer and exits the process before the normal post-install receipt callback. The reserved slot can therefore remain until its 15-minute TTL; crash/restart outcome reconciliation remains open. The updater signing key remains empty, updater artifact generation remains disabled, and installed-device signature verification has not been run.

### Enterprise identity, readiness and control-plane evidence
- Draft PR [#484](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/484) head `4b2f5474bb42e72960e60d6cc6eceabac6462419` rejects ASCII and Unicode whitespace-only OIDC audience configuration. All six observed exact-head workflows passed; no review or merge is recorded. This is configuration validation, not a production OIDC/JWKS verifier.
- Draft PR [#485](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/485) head `f09d15599c13c44c847f2f93b2fa63e8dbb08e3c` rejects unknown top-level and evidence-record fields before artifact verification. Its five observed exact-head CI, CodeQL, SBOM, RustSec and security-watch workflows passed; no review or merge is recorded. This is structural manifest validation, not cryptographic evidence authentication.
- Enterprise PR #440 is stale-base and non-mergeable; its body says it is superseded by #452. PR #452 is closed unmerged, so do not count its full readiness proposal as merged. PR #485 carries only the current-main strict unknown-field validation change.
- Enterprise control-plane source still exposes provider-neutral principal and tenant-transaction contracts rather than a production OIDC/JWKS verifier, PostgreSQL driver/pool or production composition root. Issues #90 and #353 remain open. Migration 0024 supplies a narrowly scoped authoritative membership resolver, but does not itself authenticate an HTTP caller or provide the missing service adapter.
- Remote dispatch, worker execution and Collective Defence remain disabled.

### Dependency graph reconciliation
- Public current desktop lockfile blob `c4a9e646e2814cde3fe318b09e1385680c3f802f` contains `pin-project-lite 0.2.19`; the yanked 0.2.18 dependency was resolved by merged PR #530. Remaining versions recorded by issue #542 include `chrono 0.4.45`, `glib 0.18.5`, `proc-macro-error 1.0.4`, `ttf-parser 0.25.1`, `zbus_names 3.0.0`, `zvariant 4.2.0` and `zvariant_derive 4.2.0`. Do not call the dependency graph clean; issue #542 remains open.
- Enterprise current root lockfile blob `3841c0b46c987415d4d8b7eb333469302a17e938` contains `pin-project-lite 0.2.19`, while `zbus_names 3.0.0`, `zvariant 4.2.0` and `zvariant_derive 4.2.0` remain. Issue #414 remains open for coordinated keyring/Secret Service remediation.
- RustSec workflows pass under the repository's current allowlist/policy; advisory warnings and upstream-blocked dependency work remain tracked. No lockfile was manually edited.

### Verification and release gate
- No local build or test suite was run in this environment. The new native updater branch must pass exact-head CI before its source-level changes can be considered CI-verified.
- No physical-device install, signed release publication, real OIDC provider, customer PostgreSQL deployment, production key custody, external monotonic anchor, or deployment/recovery drill was run.
- Public and Enterprise remain below the 7/10 human-testing threshold. Keep human testing and release claims blocked until the respective gates have evidence.


### Correction — Public updater native-boundary head (14 December 2026)
- The native-only updater work in PR #624 continued after the preceding entry. Latest exact head is `ffa9b7646cfa00c64ad04c370664284ce7772923`, not `52247083a40112901a434d214ee2dc84d9671b48`.
- The latest head adds a native lifecycle static guard and tests requiring the exact version recheck, native confirmation, OS-random receipt ID, reservation before download/install, bounded package timeout, and both returned success/failure receipt outcomes.
- At the latest exact-head inspection, CI, CodeQL, Android compatibility, SBOM, IPC policy parity and installer-size checks were queued/pending; security-sensitive change watch was queued; unsigned preview installers were skipped by policy. No latest-head workflow had completed yet. Earlier-head results do not transfer.
- The frontend updater capability permission list remains empty. Native receipt helpers are internal Rust functions and are no longer registered as frontend IPC commands.
- The Windows installer still exits the process before normal completion callback; its receipt reservation can expire without a reconciled result. This remains an explicit P1 recovery gap, not a verified success.
- PR #624 remains draft, unmerged and without submitted review. The native-boundary implementation is not yet CI-verified or device-tested.


### Cross-repository contract conformance and PR cleanup — 14 December 2026
- Enterprise stale-base PR #481 was retargeted for review, found non-mergeable against current main, and closed as superseded. Its unique Ed25519 negative-vector tests were ported to fresh current-main PR [#487](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/487), branch `test/task-contract-ed25519-negative-vectors-current-main-20261214`, head `769ba2ca48814faca6615b5780951052a784881b`.
- PR #487 adds verification that the fixed signature still passes and that mutation of a signed resource-limit field or signature byte is rejected. It is a test-only contract-conformance improvement; it does not implement authenticated transport, live consent, replay/lease admission, durable receipt ingestion or remote execution. Exact-head Enterprise CI, CodeQL, SBOM, RustSec and security-watch workflows were queued at inspection.
- Enterprise PR #440 was closed as superseded after confirming its set-only readiness checklist is weaker than the current-main manifest-driven readiness contract. PR #452 remains closed unmerged; do not count its historical proposal as merged. No branch was deleted.
- Public PR #624 remains the active native-updater implementation branch; current exact-head status is tracked above. Its latest checks: security-change watch, IPC policy manifest parity and SBOM passed; CI queued, CodeQL/Android/installer-size still in progress; unsigned preview installer skipped by policy.
- Public register PR #621 current head `c5d406e02b9848caa98803d52341e421dc131f17` has CI, CodeQL, SBOM and installer-size checks queued/in progress; security watch passed and unsigned preview installers skipped. It remains draft/unmerged.


### Exact-head refresh — Public updater and register branches (14 December 2026)
- Public PR #624 latest head is `b895afa18e2b171ea276c617cf1ebaf1b39aca50`. The native metadata projection now bounds version strings to 128 bytes, rejects control characters, and drops release notes above 16 KiB; package transfer remains bounded to five minutes.
- At this exact head, Rust lint, React TypeScript build, Android arm64 compile and JavaScript/TypeScript CodeQL were in progress. Rust core tests, Windows/macOS/Linux native tests, Rust/Frontend dependency audits, Rust CodeQL, IPC policy parity, SBOM, installer-size audit and security-change watch were queued. Unsigned preview installers were skipped. No previous-head success transfers.
- Public PR #621 register branch latest head is `a8ecc0e5b1cf49abb879b650f3c5d780d2d7d274`; security-change watch passed, React TypeScript build and JavaScript CodeQL passed, while Rust/native tests, dependency audits, Rust CodeQL, SBOM and installer builds were queued or in progress. It remains draft/unmerged.
- PR #624 remains draft/unmerged, mergeable at inspection, and has no submitted review. No merge or branch deletion was performed.


### Continued engineering cycle — 14 December 2026
- Reconciled the active Public and Enterprise branches against current main. Public main remains `8049197557e5e0ea23995c8c553565735146d605`; Enterprise main remains `4496efea2ef2cf932e85302bf4208a124e6ad649`.
- Public PR #624: CI at earlier head `b895afa18e2b171ea276c617cf1ebaf1b39aca50` exposed stale source guards: the guard rejected the explicitly user-clicked “Check again” action, and its native updater check did not tolerate multiline method chaining. The checker was corrected, the updater metadata lookup was classified separately as a read-only user-initiated external lookup, and tests now cover the explicit action and classification. An obsolete duplicate test class for the removed frontend updater-plugin path was removed. Latest head: `22b970750c3c416950adbaf86865c038720c429c`. Exact-head workflows were queued/in progress at this register update; no green result is claimed.
- Public updater boundaries remain incomplete for release: Windows installer process exit can interrupt normal receipt completion; restart/recovery reconciliation remains open. Updater signing public key is empty and updater artifact generation is disabled. No signed release or installed-device verification is claimed. Issue #120 remains open for the full native IPC authorization/consent/receipt matrix and recovery.
- Enterprise PR #488, branch `fix/inventory-preflight-clock-bounds-20261214`, head `27409e50e8a5589fb15aa3e216ea3954a7ddde7c`, rejects zero or non-interoperable server-clock values before model-inventory freshness arithmetic and adds regression tests. It does not authenticate the caller, persist inventory, consume replay state or grant execution rights. Exact-head Enterprise workflows were queued at this update; no CI result is claimed.
- Enterprise PR #485 exact head `f09d15599c13c44c847f2f93b2fa63e8dbb08e3c` has passing CI, CodeQL, Rust dependency audit, SBOM and security-change watch. It remains draft/unmerged and has no submitted review; its strict evidence-manifest parsing is structural validation, not artifact authentication or customer deployment evidence.
- Enterprise issues #90 and #353 remain open: production OIDC/JWKS identity, service-owned authenticated PostgreSQL transaction composition, durable persistence, protected key custody, independent rollback anchoring and customer deployment/recovery evidence are still missing. Keep remote execution and Collective Defence disabled.
- No local Rust/TypeScript builds were run. No physical-device, signed-update, real IdP, production PostgreSQL, protected-key custody, external-anchor or customer-lab tests were run. Dependabot alert endpoints remain inaccessible through the current integration; do not claim zero alerts.
- Human testing remains blocked until each product independently reaches 7/10 with evidence. Prior scores (Public 6.2/10; Enterprise 5.5/10) are carried forward, not represented as a fresh full re-audit in this batch.


### Follow-up exact-head correction — 14 December 2026
- Public PR #624 latest head advanced to `31bdaeedd73487826aac44129d00f6be74755a63`. A second CI pass exposed an over-escaped whitespace regex in the source checker and a non-canonical explanatory string in the install receipt classification. The checker now uses a real whitespace regex, the manifest uses `metadata-outcome-receipt`, and its test fixture includes the multiline native updater builder chain. Exact-head workflows for `31bdae` have just been queued/in progress; no final result is claimed.
- On the immediately preceding Public head `22b970750c3c416950adbaf86865c038720c429c`, the Rust core test job failed at the source-map guard on those two issues. React TypeScript build, Rust lint and frontend dependency audit passed; native Linux/macOS/Windows tests, Rust dependency audit and CodeQL were still running. The Ubuntu installer-size job failed during apt refresh because `packages.microsoft.com` returned HTTP 403; treat as an external runner/repository failure, not as a product-code build result.
- Public PR #624 remains draft/unmerged, no review submitted, no device verification. The updater signing key/artifacts and Windows receipt recovery remain release blockers.
- Enterprise PR #488 exact head `27409e50e8a5589fb15aa3e216ea3954a7ddde7c`: policy tests passed on Ubuntu, macOS and Windows; PostgreSQL 17 tenant-isolation job passed; PostgreSQL 16 was still running. Security-change watch and SBOM passed; CodeQL, Rust dependency audit and customer-hosted HTTP adapter workflows remained in progress. PR #488 remains draft/unmerged with no review.


## Live engineering update — 14 December 2026 (continued)

### Public AI — updater frontend dependency cleanup
- Extended draft PR #624 on branch `fix/updater-install-receipt-boundary-20261213`.
- Latest commit: `8b9b8b4c7055ce5a34bb9048845f5fc76bd64645` (parent includes native-only updater security boundary).
- Confirmed neither `apps/desktop/src/App.tsx` nor `apps/desktop/src/UpdateNotice.tsx` imports `@tauri-apps/plugin-updater`; removed that unused frontend npm dependency and its package-lock root/package entry. The native Rust updater implementation remains in place.
- Fresh exact-head workflows have started: security-sensitive change watch, IPC manifest parity, Android compatibility, installer-size audit, CodeQL and UJANI CI were queued/pending; unsigned preview installers skipped by policy. No pass is claimed yet.
- The updater Windows process-exit receipt recovery and signed artifact/key setup remain open. Keep PR #624 draft/unmerged pending all exact-head checks and review.

### Public AI — document mode preflight
- PR #623 remains draft/open/unmerged at `1b611f208c2704b055451a693cd80174256e648b`; all eight reported exact-head workflows completed successfully, with unsigned preview installers skipped by policy.
- This closes the specific preflight ordering gap for four direct document/model handlers only. Issue #120 remains open for the complete command-level capability, consent, scope, alternate invocation and receipt matrix.

### Enterprise AI — inventory clock validation
- PR #488 remains draft/open/unmerged at `27409e50e8a5589fb15aa3e216ea3954a7ddde7c`; all six reported exact-head workflows completed successfully: Enterprise CI, CodeQL, Rust dependency audit, SBOM, security-sensitive change watch and customer-hosted HTTP adapter tests.
- The change rejects zero and non-interoperable server-clock values before freshness arithmetic. It does not implement production identity, durable inventory persistence or execution authority.
- Issues #90 and #353 remain open. Keep remote execution, lease dispatch and Collective Defence disabled.

### Current verification limitations
- Dependabot alert listing remains unavailable through the connected GitHub interface; alert count is unknown, not zero.
- No local checkout/build, physical-device test, production OIDC/JWKS, production PostgreSQL service, protected key custody, external rollback anchor or customer recovery drill was run.



## Live engineering continuation — 14 December 2026 (afternoon)

This addendum records exact repository and workflow evidence inspected after the preceding register update. It supersedes earlier PR-head status statements only where the same PR and commit are identified below.

### Public repository baseline and current implementation branches
- Public `main` remains `8049197557e5e0ea23995c8c553565735146d605`.
- Draft PR [#625](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/625), head `504791f047b75d6a512d1a487be111e89ef690a1`, adds AES-256-GCM v3 metadata AAD tamper-rejection tests. All eight applicable exact-head workflows passed; unsigned preview installers were skipped by policy. This is unit-test evidence, not OS credential-vault, DB permission, backup/export or device recovery proof.
- Draft PR [#626](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/626), head `199844edb6d89c395f8f49986ee4d71aed4f2bef`, extends the global IPC denial-before-dispatch matrix to all seven peer-preview command names. CI, CodeQL, installer-size, IPC policy parity, SBOM and security-change watch passed. The Android ARM64 workflow initially failed only at Gradle dependency resolution because Maven Central returned HTTP 429 for Kotlin 2.3.21 artifacts; Rust Android compilation itself passed. The failed Android job was re-run and remained in progress at this inspection. Unsigned preview installers were skipped by policy. This test exercises the global dispatch gate and does not enable peer execution or replace command-specific authorization.
- Draft PR [#624](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/624), head `8b9b8b4c7055ce5a34bb9048845f5fc76bd64645`, removes the unused frontend updater package dependency after native-only updater migration. Its CI, CodeQL, installer-size, IPC parity, SBOM and security-change watch passed. Android APK assembly initially failed at Gradle dependency resolution with the same Maven Central HTTP 429; the failed job was re-run and remained in progress at this inspection. Unsigned preview installers were skipped by policy. Windows process-exit receipt recovery, signing-key configuration, signed artifact generation and installed-device verification remain open.
- Public PR #623 remains draft/unmerged at `1b611f208c2704b055451a693cd80174256e648b`; its previously reported eight exact-head workflows passed. It rejects non-local modes before runtime probes for four direct document/model handlers only.

### Public issue #120 remains open
- The live IPC map and handler source were rechecked. Global trusted-window/origin dispatch denial is only the first boundary; command-specific capability, consent, scope, cancellation and receipt behavior remain handler responsibilities.
- The local Ollama adapter currently builds its client with redirect policy disabled and `.no_proxy()`, uses loopback-only URLs, and applies bounded connection/request/response limits. This is source inspection, not a physical network-isolation test.
- Selected-folder import and local search use native pickers, scoped traversal and cancellation-aware workers. Optional encrypted local-search cache persistence is wrapped in the shared local-state receipt boundary when enabled.
- The issue remains open for complete command-by-command policy and alternate invocation review, handler-level negative tests, crash/restart receipt recovery, and proof that all sensitive side effects are denied before execution. Do not treat the command policy map or source-order tests as complete runtime authorization evidence.

### Verification limitations
- No local Rust or TypeScript build/test was run in this environment. No Android APK was successfully produced by the failed attempts; retry status was still in progress.
- Maven Central HTTP 429 is an external dependency-resolution failure, not evidence of a Rust compile defect. Do not mark Android package build as passed until the rerun completes.
- Dependabot alert listing remains unavailable through the connected GitHub interface; alert count is unknown, not zero.
- Public remains below the 7/10 human-testing threshold. No human testing or release claim is made.



### Public PR #626 Android retry result — 14 December 2026
- The Android ARM64 compatibility workflow rerun completed successfully on exact head `199844edb6d89c395f8f49986ee4d71aed4f2bef`.
- All eight applicable exact-head workflows are now successful: UJANI CI, CodeQL, installer-size audit, security-sensitive change watch, native IPC policy manifest parity, SBOM and Android compatibility; unsigned preview installers were skipped by policy.
- PR #626 remains draft/open/unmerged pending review. This establishes CI build/test evidence only, not physical-device installation, runtime behavior or production peer execution.


## Live engineering continuation — 15 December 2026

### Verified repository baselines
- Public `main`: `8049197557e5e0ea23995c8c553565735146d605`. Current `push` runs for UJANI CI, CodeQL and SBOM completed successfully.
- Enterprise `main`: `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. Current `push` runs for Enterprise CI, CodeQL, SBOM, Rust dependency audit and customer-hosted HTTP adapter completed successfully.
- These are main-branch automated checks only; they do not prove installed-device or production-service workflows.

### Public active PRs and issue #120
- PR #626 remains draft/open/unmerged at exact head `a3367a5964edb14e9452dd0df35d1ec199594174`. UJANI CI, CodeQL, security-sensitive change watch, IPC policy manifest parity, SBOM and Android compatibility passed. The Linux and Windows installer-size jobs passed; the macOS job was cancelled, so the installer-size workflow concluded failure. A retry of the cancelled macOS job was requested on 15 December; its result is pending and must be checked before marking this workflow green. This PR extends the global untrusted-origin denial-before-dispatch test only; it does not complete handler-level authorization.
- PR #625 remains draft/open/unmerged at `504791f047b75d6a512d1a487be111e89ef690a1`; the history v3 AES-GCM metadata AAD tamper tests passed the recorded exact-head workflows. The public AAD domain-separation constant is not a secret key; any CodeQL alert must remain scoped/triaged rather than silently dismissed.
- PR #624 remains draft/open/unmerged; do not promote prior-head results. Native-only updater code has known Windows process-exit receipt-recovery gap, and signing key/artifact generation remain unconfigured. Recheck its current head and all workflows before further action.
- PR #623 remains draft/open/unmerged; its narrow local-mode preflight change covers four direct document/model handlers, not the full command matrix.
- Issue #120 remains open. Required work still includes complete command-to-capability/consent/scope matrix, handler-level denial-before-side-effect tests, alternate invocation coverage, persistent-state failure denial, and receipt coverage/recovery for all side effects. The global IPC origin gate and policy-map parity are not sufficient acceptance evidence.

### Enterprise active PRs and production boundary
- PR #494 remains draft/open/unmerged at exact head `6c4fe459b68911c14724cc8376bffc2b7b8b3717`; Enterprise CI, CodeQL, SBOM, Rust dependency audit, customer-hosted HTTP adapter and security-sensitive change watch all passed. It composes an async overview service with an explicitly injected opt-in telemetry ingest service. It does not implement OIDC/JWKS, durable replay/persistence, production key custody or a deployed listener.
- PR #489 adds verified-principal/tenant-transaction router composition; PR #490 adds forged tenant/role hint rejection tests. Both remain separate drafts; do not duplicate their unique work inside #494. Fake verifier/transaction tests are not production IdP or PostgreSQL evidence.
- PR #486 is the existing Enterprise register update, but its recorded base SHA is the prior Enterprise main `4496efea2ef2cf932e85302bf4208a124e6ad649`, behind current main `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. Rebase/reconcile before merge; no stale-base merge is authorised by this evidence update.
- Enterprise issue #90 remains open for customer-selected OIDC/JWKS, authoritative membership/revocation, PostgreSQL transaction/pool adapter, durable audit and replay persistence, protected key custody, external monotonic anchor, TLS/deployment and backup/recovery. Keep remote execution, lease dispatch and Collective Defence disabled.

### Cross-repository contract and model inventory
- Existing task-contract v1 and model/runtime inventory v2 remain the approved shared schema copies; prior verified blob identities remain the compatibility baseline. No third repository or duplicate abstraction was introduced.
- Schema parity does not prove live authenticated transport, atomic consent/replay acceptance, durable inventory persistence or signed receipt ingestion. Those remain integration tasks.
- Public model choice remains user-controlled. Enterprise inventory remains limited to enrolled/authorised devices and privacy-minimised metadata; no prompts or private content are shared.

### Evidence limitations and next sequence
- Dependabot alert listing and branch-protection configuration are not established by the connected GitHub fetch results; alert count/settings remain unknown, not zero/verified.
- No local checkout build, physical-device test, signed release, production IdP, production PostgreSQL, KMS/HSM, external rollback anchor or customer deployment/recovery drill was performed in this run.
- Next: finish Public #120 handler-level authorization/receipt matrix; continue Enterprise #90 service-owned identity/tenant transaction boundary with execution disabled; run shared cross-implementation contract vectors and verify the cancelled Public macOS installer job retry. Preserve draft/unmerged state pending independent review and exact-head evidence.


### Scheduled workflow correction — 15 December 2026
- Public scheduled UJANI CI run `49345583190` completed with conclusion `failure` because the macOS native-test job `151852357489` was cancelled. Rust core tests, Rust lint, Linux native tests, Windows native tests, React TypeScript build, frontend dependency audit, Rust dependency audit and workflow lint all passed in that run. This is not an all-green cross-platform CI result.
- A retry of the cancelled macOS native-test job was requested on 15 December; it was still pending/in progress at the latest refresh. Verify the rerun before marking scheduled CI green.
- Public scheduled CodeQL `49418984283` and SBOM `49375994799` passed. Scheduled parser-fuzz smoke `49227719152` passed.


## Live parallel engineering continuation — 15 December 2026 (run 2)

### Default-branch baselines and main CI
- Public `main`: `8049197557e5e0ea23995c8c553565735146d605`; Enterprise `main`: `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. No main-branch code merge occurred in this pass.
- Current main push workflows passed: Public UJANI CI, CodeQL and SBOM; Enterprise Enterprise CI, CodeQL, SBOM, Rust dependency audit and customer-hosted HTTP adapter.
- Public scheduled CI run `49345583190` is now green after retrying cancelled macOS native test job `151793200267` (retry job `152198749069`). Public scheduled CodeQL `49418984283`, SBOM `49375994799` and parser-fuzz smoke `49227719152` passed. Enterprise scheduled CI `49302137605`, SBOM `49378884134` and dependency audit `49370596620` passed.

### Public PR verification and new P0 validator fix
- PR #626 exact head `a3367a5964edb14e9452dd0df35d1ec199594174`: UJANI CI, CodeQL, security-sensitive change watch, native IPC policy manifest parity, SBOM, Android compatibility and installer-size audit all passed. The macOS installer-size job was cancelled on the first attempt and later passed on retry; all three Linux/Windows/macOS installer jobs are now successful. Unsigned preview installers were skipped by policy. PR remains draft and has no independent review.
- PR #624 exact head `8b9b8b4c7055ce5a34bb9048845f5fc76bd64645`: UJANI CI, CodeQL, installer-size audit, security-sensitive change watch, IPC manifest parity, SBOM and Android compatibility passed; unsigned preview installers skipped. Windows updater process-exit receipt recovery and signing-key/artifact generation remain unresolved; do not treat green CI as updater release completion.
- PR #625 exact head `504791f047b75d6a512d1a487be111e89ef690a1`: UJANI CI, CodeQL, installer-size audit, security-sensitive change watch, IPC manifest parity, SBOM and Android compatibility passed; unsigned preview installers skipped. This remains unit-test evidence for AES-GCM metadata AAD, not OS key custody/recovery evidence.
- New PR #627, `fix/security: reject read-only receipt classification for local execution`, branch `fix/execution-receipt-classification-guard-20261215`, exact head `be8a577a163985b1207c34d715eeeab5c77e2b38`. Commits: `f22c82932528fa6dd095b6a5f0ee14dfbf1dc11b` and `be8a577a163985b1207c34d715eeeab5c77e2b38`. It adds local model/tool/document/image execution classes to the validator's prohibition on `none-read-only` receipts and adds negative regression cases. This closes a static audit-rule gap only; it does not implement or prove runtime receipt emission. Exact-head CI was still running at last inspection: React TypeScript and frontend dependency audit passed; native Linux/Windows/macOS tests, Rust core/lint/dependency audit, installer builds, CodeQL and SBOM were in progress. Do not merge before exact-head checks and independent review.
- Public issue #120 remains open for actual command-specific capability/consent enforcement, denial-before-side-effect runtime paths, alternate invocation coverage, receipt reservation/completion/recovery, updater integration and physical-device verification. The global IPC origin gate and manifest validator are not substitutes for handler-level proof.

### Enterprise PR #494 integration test improvement
- Added a route-composition regression asserting that both the async operator-overview endpoint and opt-in device telemetry endpoint retain `Cache-Control: no-store` and `X-Content-Type-Options: nosniff` when mounted on the same router.
- Initial commit `786c780566f78b5696a58b440c027fd42a580740` failed the formatter-only check because assertion chains exceeded rustfmt width. Corrected in commit `bc4c58b354d3d19367e2d2a1388705b5d3619276`; this is the current PR #494 head. New exact-head workflows were pending at last inspection. The previous formatting failure belongs to the superseded head and is not transferable as a pass/fail for the corrected head.
- PR #494 remains draft. Its host-provided service composition still does not implement OIDC/JWKS, production PostgreSQL persistence, device signature verification, durable replay claims, KMS/HSM key custody or deployment. No worker dispatch authority is added.
- PRs #489 and #490 have successful earlier exact-head workflows but are based on Enterprise main `4496efea2ef2cf932e85302bf4208a124e6ad649`, behind current main `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. Do not merge without refreshing/reviewing their base. Their fake verifier tests are not production IdP evidence.

### Cross-repository contract and Model Intelligence
- Keep existing mirrored task-contract v1 and model/runtime inventory v2 artifacts; do not add a third schema/repository. Source-level parity does not prove authenticated live transport, atomic dual-consent/replay acceptance, durable inventory projection or signed receipt interoperability.
- Public retains personal-device discovery and explicit user model selection. Enterprise retains inventory of enrolled/authorised devices with privacy-minimised capability/resource metadata. Prompts and private content are excluded.

### Ordered next work and blockers
1. Public #120: move from static manifest/origin checks to real handler-level capability/consent and receipt boundary tests; prioritize updater recovery and document/PDF side effects.
2. Enterprise #90: continue the host-owned identity/tenant transaction boundary; keep worker execution, lease dispatch and Collective Defence disabled until durable replay/consent, key custody, isolation and recovery pass end-to-end.
3. Cross-repo: add shared task-envelope/status/receipt conformance vectors and stale/revoked model-inventory cases without cross-product runtime dependency.
4. Reconcile stale Enterprise register PR #486 onto current main before any merge consideration.
- Production Enterprise issuer/audience and membership configuration, database deployment/backup, KMS/HSM, external rollback anchor and customer deployment credentials are external dependencies. Physical-device tests, signed releases and real deployment/recovery drills were not performed in this run.


### Exact-head verification refresh — 15 December 2026, final observation
- Public PR #627 current head `be8a577a163985b1207c34d715eeeab5c77e2b38`: passed React TypeScript build, Rust core tests, frontend dependency security audit, GitHub Actions workflow lint, security-sensitive change watch, JavaScript/TypeScript CodeQL analysis and locked Rust/frontend SBOM. Rust lint, Rust dependency audit, Rust CodeQL, Linux/Windows/macOS native tests and Linux/Windows/macOS installer builds were still in progress at final observation. Unsigned preview installers were skipped. The overall CodeQL aggregate check was neutral while the Rust CodeQL job was still running; do not mark CodeQL complete. PR remains draft/unreviewed.
- Enterprise PR #494 current head `bc4c58b354d3d19367e2d2a1388705b5d3619276`: formatting and isolated control-plane HTTP tests passed; Ubuntu and macOS policy tests and PostgreSQL 16/17 tenant-isolation jobs passed; security-sensitive change watch and SBOM passed. Windows policy tests, Clippy, RustSec audit, CodeQL and HTTP adapter dependency audit remained in progress at final observation. PR remains draft/unreviewed. The prior formatter failure was on superseded head `786c7805...` and was fixed in `bc4c58b3...`; no current-head formatter failure was observed.
- Public canonical register PR #621 current head is `9850c15cdc7a5b8c0ee2f8a22b895114a66d7514`; its new exact-head workflow set was queued/in progress after the evidence update. Do not merge until those checks and review complete.
- Branch-protection reads for both repositories returned GitHub API 403 (resource not accessible by the connected integration). Required-review and branch-protection configuration therefore remains unverified, not assumed enabled. Dependabot alert listing also remains unverified.
- No PR was merged in this run. All PRs #621, #627 and #494 remain drafts/unreviewed. Keep exact-head checks distinct from the main-branch baseline.


## Cross-product development continuation — 15 December 2026 (current run)

### Live baseline and earlier scheduled automation
- Public default branch `main` is `8049197557e5e0ea23995c8c553565735146d605`; Enterprise default branch `main` is `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`.
- Public main push workflows on that exact SHA: UJANI CI, CodeQL and SBOM passed. Scheduled runs on that same SHA: CI `49345583190`, CodeQL `49418984283`, SBOM `49375994799`, parser-fuzz smoke `49227719152` all passed. Earlier macOS cancellation was resolved by retry; do not count the cancelled attempt as a pass.
- Enterprise main push workflows on `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`: Enterprise CI, CodeQL, SBOM, Rust dependency audit and customer-hosted HTTP adapter passed. Scheduled CI `49302137605`, SBOM `49378884134`, Rust dependency audit `49370596620` passed. The earlier scheduled CodeQL run `49240664229` targeted the preceding main SHA `4496efea...`; latest-main CodeQL push run is the authoritative result.
- Repository branch API returned only the first 100 alphabetically ordered branches; it is not a complete branch inventory. Dependabot alert endpoint and branch-protection settings were not available through the connected GitHub API permissions. Open Dependabot PRs were reviewed, but this is not a complete alert report.

### Public implementation and PR status
- Extended existing Public PR #626 on branch `test/ipc-denial-coverage-expand-20261214` rather than opening a duplicate. New commits: `d0580d91550bfbde52177eefeaec770e46df3af2` and formatting follow-up `16bf2b0c63b10a87e6e840267b14da6c021088dc`. Added an explicit scoped-read regression assertion for `list_task_history`, matching its corrected policy classification as a user-data-disclosing read rather than a mutation. PR #626 remains draft, mergeable, unreviewed; exact-head workflows for `16bf2b0...` were queued/pending at final observation. Prior green results on `a3367a...` or `199844e...` do not transfer to the new head.
- Public PR #627 remains open/draft at `be8a577a163985b1207c34d715eeeab5c77e2b38` (receipt-classification validator fix). Earlier exact-head partial successes are recorded above; latest full exact-head status must be checked before merge. No review submitted.
- PR #623 (document-mode preflight), #625 (history AAD tamper tests), #624 (native updater), #622 (task-envelope Ed25519 negative vectors), #610 (broader security/receipt audit) remain distinct open work. Avoid reimplementing their changes. PR #610 remains broad and must be refreshed/reviewed against current main before any merge decision.
- Public issue #120 remains open. Static policy classification, IPC origin denial and selected workflow preflight checks are not yet a complete command-by-command capability/consent/receipt authorization boundary. Runtime receipt coverage, updater process-exit recovery, model-download receipt semantics, alternate invocation paths and physical-device tests remain gaps.

### Enterprise implementation and PR status
- Extended Enterprise PR #494 on branch `feat/async-tenant-overview-telemetry-router-20261214`. New commits: `8aa4f5a75cbd95f041dde1a214aa9857661d7f94`, `37bb3ae5cfe798195db27227a9cf1d1ec4d7c7f2`, and `70da4fbc6da14b23d1830b86bd01c86d89e63998`. Added a customer-host composition helper combining the verified-principal tenant overview transaction with the bounded telemetry route; the telemetry adapter remains separately injected and contractually responsible for signature, active trust, dual consent, replay and atomic persistence. Added a regression proving forged tenant/role headers cannot change the verified viewer principal or transaction tenant when both routes share the composed router. This remains adapter composition with test fakes, not a production IdP/database implementation.
- PR #494 base is current Enterprise main `15bc729...`; current head `70da4fbc...` is mergeable/draft. Previous head `bc4c58b...` had Enterprise CI, SBOM, RustSec, security-change watch and customer-hosted HTTP adapter checks pass, with CodeQL pending. All exact-head workflows for `70da4fb...` were queued/pending at last observation. No independent review.
- Existing PR #489 (verified tenant overview helper) and #490 (forged tenant/role header test) are stale-base branches from `4496efea...`. Their unique route-composition and spoofing-test intent has now been ported into current-main PR #494 in a stronger combined-router form. Do not merge stale #489/#490. Keep them open only until #494 current-head CI/review confirms the port; then close as superseded without deleting branches.
- Enterprise PR #486 (evening backlog docs) is also based on `4496efea...`, not current main. It is not a production integration and must not be merged without rebasing/reconciliation. PR #487 is the separate task-contract signature negative-test port; PR #484 blank-audience guard and #485 readiness manifest strictness remain separate.
- Enterprise issue #90 and #353 remain open. The typed identity/principal and tenant transaction abstractions are not OIDC/JWKS, a durable membership adapter, a PostgreSQL pool/RLS deployment, durable audit, protected KMS/HSM keys or an externally anchored rollback service. Telemetry is not safe to expose until a production adapter enforces signed identity, current owner and organisation consent, replay/sequence checks and atomic sample/audit commit. Worker dispatch remains disabled.

### Integration and model intelligence boundary
- Public and Enterprise continue to mirror versioned task-envelope and model/runtime inventory contracts without runtime dependency on each other. Public inventories personal-device runtimes and requires explicit owner model selection; Enterprise inventories enrolled/authorised devices with privacy-minimised metadata. No prompts or private content are shared.
- Contract-vector tests prove schema/cryptographic serialization behavior only; they do not prove live authenticated transport, atomic dual consent, durable replay claims, signed execution receipt interoperability or production model telemetry.

### Ordered cross-repository backlog (deduplicated)
1. **P0 Public #120:** command-level capability/consent enforcement before side effects; receipt reserve/complete/recovery for all state-changing paths; updater restart reconciliation; PDF/Ollama cancellation and platform-specific safety.
2. **P0 Enterprise #90/#353:** production customer IdP adapter and server-owned tenant identity; PostgreSQL tenant transaction factory/RLS and durable audit; key custody/rotation/revocation and external rollback anchor; deployment/recovery tests.
3. **P0 Enterprise trust:** authenticated signed telemetry with owner+organisation consent, durable replay/sequence claims and atomic audit; no dispatch until the complete device-trust/lease/isolation/receipt lifecycle passes.
4. **P1 integration:** cross-language task/receipt conformance vectors for unknown fields, expiry, replay, revoked identities, privacy labels and bounded resources; no product dependency introduced.
5. **P1 Public model intelligence:** complete discovery -> explicit model choice -> hardware fit -> actual Ollama inference, including no-model/stale/unsupported-runtime and owner-policy conflicts.
6. **P1 Enterprise model intelligence:** authenticated enrolled-device inventory freshness/revocation and evidence-qualified model-to-task matching, preserving source/confidence and privacy boundaries.
7. **P1 usability/release:** operator console service-backed data and onboarding; Public first-use, OS-backed everyday workflows, supported platform/install/upgrade/uninstall evidence.

### Current-run commits and exact-head status
- Public PR #626 head `16bf2b0c63b10a87e6e840267b14da6c021088dc`: all eight workflow runs were queued/pending at final observation except unsigned preview installer workflow, which was skipped by policy. No current-head green claim.
- Enterprise PR #494 head `70da4fbc6da14b23d1830b86bd01c86d89e63998`: six exact-head workflow runs were queued/pending at final observation. No current-head green claim.
- No PR was merged, no branch deleted, no release published. Both #626 and #494 have no submitted human review. Main-branch CI is green, but the current feature-head verification is still running.
- Physical-device tests, production signing, real OIDC/customer PostgreSQL deployment, KMS/HSM, backup/restore and external anti-rollback drills were not performed.


### Additional cross-repository contract work — 15 December 2026
- Public PR #622 exact head `9f2af5fc8fed74baf20aca548fc8e56368888b32`, base current Public main `8049197557e5...`: UJANI CI, CodeQL, SBOM, security-sensitive change watch and installer-size audit passed; unsigned preview installers skipped. This is a valid exact-head automation result, but PR remains draft/unreviewed and covers cryptographic negative vectors only.
- Enterprise stale-base PR #487 (`769ba2ca...`, base `4496efea...`) had the same unique negative Ed25519 task-envelope tests but was behind current Enterprise main. Ported those changes to new current-main PR #495, branch `test/task-contract-ed25519-negative-vectors-main-20261215`, commit/head `0311b0f83e6f320fbd80a0cf1c375f282fd3e725`, base `15bc729...`. It verifies valid signature acceptance, signed resource-limit mutation rejection and signature-byte tamper rejection while preserving NUL-terminated domain separation. Exact-head Enterprise CI and Rust dependency audit were queued at last observation; no test pass claimed. Keep #495 draft until exact-head checks and review.
- The Public and Enterprise schema copies remain identical in scope and version. No schema change, transport, replay store, lease, dual-consent authority, receipt ingestion or remote execution was introduced by these tests. The stale Enterprise #487 should be closed as superseded only after #495 exact-head checks pass; retain its branch.
- Public PR #626 head `16bf2b0c63b10a87e6e840267b14da6c021088dc`: native IPC policy parity and security-sensitive change watch passed; UJANI CI, Android, installer audit, SBOM and CodeQL remained queued/in progress. Unsigned preview installers skipped.
- Enterprise PR #494 head `70da4fbc6da14b23d1830b86bd01c86d89e63998`: security-sensitive change watch passed; Enterprise CI, HTTP adapter, CodeQL, SBOM and RustSec audit remained in progress. No current-head pass claim.
- Canonical register PR #621 head after the preceding update is `56965472f7f9b152bbef207d0410aa6bfc6433ab`; its CI workflows were queued/pending. No merge in this run.


### Final reconciliation update — 15 December 2026
- Ported Enterprise task-contract PR #487 is now closed as superseded (not merged); comment #7721407277 records that its branch is retained and its unique tests now live in current-main PR #495. No branch deletion.
- Public PR #622 exact head `9f2af5fc8fed74baf20aca548fc8e56368888b32` has all six applicable workflow runs successful: UJANI CI, CodeQL, SBOM, security-sensitive change watch and installer-size audit. Unsigned preview installers skipped. It remains draft/unreviewed.
- Public PR #626 exact head `16bf2b0c63b10a87e6e840267b14da6c021088dc`: policy-manifest parity and security-sensitive change watch passed; CI, Android, installer-size audit, SBOM and CodeQL were still queued/in progress. No full exact-head green state.
- Enterprise PR #494 exact head `70da4fbc6da14b23d1830b86bd01c86d89e63998`: security-sensitive change watch passed; Enterprise CI, HTTP adapter, CodeQL, SBOM and RustSec audit were still in progress. No full exact-head green state.
- Enterprise PR #495 exact head `0311b0f83e6f320fbd80a0cf1c375f282fd3e725`: Enterprise CI, RustSec, CodeQL, SBOM and security-sensitive change watch were queued at observation. No exact-head check pass claimed.
- Public canonical register PR #621 current head `c6bcd72e93985f717feab2e6fa3c2be37c6a22c6`; no workflow run was returned for that head at final observation. Do not infer green CI from earlier register commits.
- Enterprise stale-base PRs #489/#490 still await current-main #494 checks before being closed as superseded. Enterprise backlog PR #486 remains stale-base. No release or merge occurred.


### Final exact-head and completion-gate snapshot — 15 December 2026
- Current feature heads: Public PR #626 `16bf2b0c63b10a87e6e840267b14da6c021088dc` (base `8049197557e5...`); Enterprise PR #494 `2e56545a9027ba284ac0613733f2f6c75fc89144` (base `15bc729...`); Enterprise PR #495 `0311b0f83e6f320fbd80a0cf1c375f282fd3e725` (base `15bc729...`); Public register PR #621 `6c0da02c27acff5b347a795e0142046c8cfbeaef` (base `8049197557e5...`). All four PRs remain draft and mergeable; no submitted reviews on #626/#494/#495. No PR merged.
- Public #626 latest observed: IPC policy manifest parity and security-change watch passed; SBOM passed; CI queued, Android in progress, installer size audit in progress, CodeQL pending; unsigned preview installers skipped. Exact head not green.
- Enterprise #494 latest observed after the new query-hint test: all six workflows (CI, CodeQL, SBOM, RustSec, security-change watch, HTTP adapter) queued/pending; no exact-head pass yet.
- Enterprise #495 latest observed: RustSec in progress; CI, CodeQL, SBOM and security-change watch queued. No exact-head pass yet.
- Public #621 register PR latest observed: CI, CodeQL, SBOM, security-change watch and installer audit queued/pending; unsigned preview installers skipped. No current-head green claim.
- Enterprise PR #487 is closed as superseded by #495 (not merged; branch retained). Enterprise PRs #489/#490 remain open but stale-base on `4496efea...`; their unique helper/spoofing-test intent is now represented in #494. Do not merge them. Close as superseded only after #494 exact-head checks/review are complete. Enterprise PR #486 is also stale-base and not canonical.

### Independent completion scoring (testing evidence reported separately)
Scores are engineering self-assessment across architecture, core workflow completeness, security boundaries, integration, usability and operational/release maturity; they are not certification or production claims.
- **Public AI: 6.1/10.** Strengths: local-first Tauri/Rust architecture, real Ollama discovery/selection/inference path, bounded filesystem/PDF handling, consent and receipt foundations, IPC origin gate, and green main CI/CodeQL/SBOM plus parser-fuzz evidence. Deductions: issue #120 command-specific authorization/receipt coverage remains incomplete; updater recovery/signing, PDF isolation on supported platforms, onboarding and physical-device validation remain; latest feature PR #626 checks are not complete.
- **Enterprise AI: 5.2/10.** Strengths: tenant identity/principal abstractions, transaction-local tenant boundary contract, audit-before-response semantics, durable trust/reservation primitives, typed inventory v2, PostgreSQL 16/17 isolation CI and read-only service router. Deductions: no production OIDC/JWKS/membership adapter, no customer PostgreSQL pool/deployment composition, durable telemetry replay+dual-consent adapter, KMS/HSM custody, external anti-rollback, isolation, lease recovery or deployed service; operator console remains short of end-to-end service-backed operation.
- Both are below the required 7/10 human-testing gate. Do not begin human testing yet. Automated CI results are not physical-device or production deployment evidence.

### External and manual acceptance still outstanding
- Public: physical Windows/macOS/Linux install/upgrade/uninstall and local inference/PDF workflows; Android install/runtime if supported; signed updater artifacts and Windows restart/receipt recovery; production signing credentials.
- Enterprise: customer-selected OIDC issuer/audience/client and membership integration; PostgreSQL deployment credentials/roles/RLS; KMS/HSM key provider and rotation/recovery; independent monotonic anti-rollback service; HTTPS deployment, backup/restore and rollback drills; real enrolled device telemetry with both owner and organisation consent; external security review.
- Shared: cross-language end-to-end authenticated transport, durable replay/expiry/consent revocation and signed receipt ingestion tests; no prompts/private content shared; no Public↔Enterprise runtime dependency.


### Workflow progress refresh — final observation on 15 December 2026
- Public PR #626 head `16bf2b0c63b10a87e6e840267b14da6c021088dc`: security-change watch, IPC policy manifest parity and SBOM passed; CI and CodeQL queued; Android and installer-size audit in progress; unsigned preview installers skipped.
- Enterprise PR #494 head `2e56545a9027ba284ac0613733f2f6c75fc89144`: all six exact-head workflows remained queued/pending at this observation. Its earlier head `70da4fbc...` results are superseded.
- Enterprise PR #495 head `0311b0f83e6f320fbd80a0cf1c375f282fd3e725`: security-change watch passed; RustSec and CodeQL in progress; Enterprise CI and SBOM queued.
- Public canonical register PR #621 head `ad4c4d4fc76daf303ff54a14e08a11e3d1be59e9`: security-change watch passed; CI, CodeQL, SBOM and installer-size audit queued; unsigned preview installers skipped. The new register commit below will have its own fresh exact-head workflows; earlier register-head checks do not transfer.


## Next engineering batch — 15 December 2026 (live continuation)

### Baseline revalidation
- Public main remains `8049197557e5e0ea23995c8c553565735146d605`; Enterprise main remains `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. No default branch was modified.
- Public PR #626 exact head `16bf2b0c63b10a87e6e840267b14da6c021088dc` is now fully green across CI, Linux/Windows/macOS native tests, Android, CodeQL, SBOM, installer-size audit, IPC parity and security watch. Unsigned preview installers skipped. It remains draft/unreviewed.
- Public PR #628 exact head `5499195fd9682123e6905c038f82f106959b0f0a`: CI, CodeQL, SBOM, security watch and installer-size audit passed. Android job initially failed because Maven Central returned HTTP 429 resolving Kotlin Gradle 2.3.21 plugin artifacts; the Android job was retried and was still in progress at final observation. Treat as external registry rate limiting unless retry shows otherwise, not as a source compile failure.

### Public model-download cancellation
- PR #628 `test/ollama-pull-cancellation-closes-response-20261215` strengthens `pull_cancellation_aborts_an_active_progress_stream`: after the first progress event, the test cancels the task and proves the incomplete HTTP response body is closed before the server test exits. This supplements the existing pending-response cancellation test. No runtime feature behavior was changed by this PR.
- Issue #120 confirms the managed model-pull command is deliberately fail-closed because exact registry artifact digest/licence/download size and Ollama daemon model-store path/free-space evidence are unavailable. The command already reserves receipt capacity before any download, asks native consent and persists a privacy-minimised receipt if the gate is ever enabled. Do not remove the fail-closed gate or describe model downloads as available.

### Enterprise current-main security ports
- PR #496 `fix/identity-trim-audience-current-main-20261215`, head `1984081bf26fffed3bb09600805fa410657eb09b`, base current Enterprise main: ported unique #484 fix; whitespace-only OIDC audience now rejected using `trim().is_empty()`, with ASCII tab/space and Unicode NBSP/EM-space tests. This is validation only, not a production OIDC verifier. Security watch passed; Enterprise CI, HTTP adapter, CodeQL, SBOM and RustSec were running.
- PR #497 `fix/readiness-reject-unknown-fields-current-main-20261215`, head `760c72758a9e3fe677b5e288ec19d257f8aac20d`, base current Enterprise main: ported unique #485 strict evidence-manifest parsing, excluding stale register-only documentation. Unknown top-level and evidence-record fields fail closed before artifact verification; tests assert the verifier is not invoked. This is structural validation, not artifact authentication. Security watch passed; Enterprise CI, CodeQL, SBOM and RustSec were running.
- Stale-base PRs #484/#485 are not to be merged. Their unique code has been ported to #496/#497; close as superseded only after exact-head checks and independent review. Branches retained.
- Enterprise PR #494 current head `fecdd5a930abd598ad1898f783ce97a469f9d0ad`: fixed the sole observed prior HTTP adapter failure (two rustfmt layout differences). On this head Enterprise CI and SBOM passed; security watch passed; HTTP adapter, CodeQL and RustSec were still running. The preceding head's HTTP adapter failed formatting only; it did not demonstrate a runtime behavior failure.
- Enterprise PR #495 exact head `0311b0f83e6f320fbd80a0cf1c375f282fd3e725` completed CI, CodeQL, SBOM, RustSec and security watch successfully. It remains draft/unreviewed and proves cryptographic test vectors only.

### Cross-repository open review and integration state
- PR #626 is exact-head green but still draft and has no independent review. Do not merge solely on CI.
- PR #628 is draft/unreviewed; Android retry pending.
- PR #494, #496 and #497 are draft and awaiting exact-head verification/review. #495 is exact-head green but draft/unreviewed.
- Public PR #591 and #610 are stale-base/non-mergeable and require careful rebase/reconciliation; do not merge. Enterprise PR #489/#490 and #486 remain stale-base; no merge.
- No PR merged, no branch deleted, no release published.

### Continuing priorities
1. Public #120: runtime command-by-command capability and consent enforcement, side-effect ordering, receipt recovery and alternate Tauri invocation coverage. Existing source-order checker is a guard, not proof of runtime behavior.
2. Enterprise #90: real customer OIDC/JWKS and membership adapter, durable PostgreSQL tenant-scoped transaction factory/RLS and audit, protected key custody and external monotonic rollback.
3. Enterprise telemetry: production signed-device adapter with current owner+organisation consent, durable replay/sequence claims and atomic telemetry/audit transaction. No dispatch.
4. Public #628: verify Android retry; maintain stream cancellation and progress byte/event limits.
5. Cross-language task/receipt conformance for expiry, unknown fields, stale consent, revoked devices, replay and privacy labels.
6. Model Intelligence: Public explicit model selection -> actual local inference; Enterprise authenticated enrolled-device inventory freshness and task matching.

### External gates unchanged
- No physical-device installation or user workflow tests; no production IdP/PostgreSQL/KMS/HSM, external rollback anchor, HTTPS deployment, backup/restore or independent security review. Public and Enterprise remain below the 7/10 human-testing threshold; keep human testing gated.


### Engineering continuation — 15 December 2026 (afternoon)

- Public PR #628 exact head `5499195fd9682123e6905c038f82f106959b0f0a`: UJANI CI, Android native compatibility, CodeQL, SBOM, installer-size audit and security-change watch all passed. Unsigned preview installers were skipped by policy. The Android retry is now successful; the prior Maven Central HTTP 429 did not persist.
- Public PR #629 `fix/document-workflow-optional-translation-plan`, exact head `20c8807f16a173009252ba94330da399b8ddee50`, base `8049197557e5e0ea23995c8c553565735146d605`: document task graph now includes `translate.text` only when a translation language was requested. A regression test covers both summarize-only and summarize-plus-translation graphs. This corrects a mismatch between the optional translation behavior in the document engine and the unconditional planner node. It retains local mode validation, local capability planning, cancellation, receipt reservation and managed execution. Exact-head CI, Android, IPC parity, SBOM, installer audit and CodeQL are queued/in progress; no pass claimed beyond security-change watch. PR remains draft/unreviewed.
- Public PR #627 exact head `be8a577a163985b1207c34d715eeeab5c77e2b38`: CI, CodeQL, SBOM, installer-size audit and security-change watch passed; unsigned preview installers skipped. This is a static policy-manifest validator/test change, not runtime receipt wiring. PR remains draft/unreviewed.
- Public PR #621 register update head `774f7ec336fb319d0dbc1a97e1b0fe3e827f2a09`: CI, CodeQL, SBOM, installer-size audit and security-change watch passed; unsigned preview installers skipped. Register branch remains draft/unreviewed.
- Enterprise PR #494 exact head `fecdd5a930abd598ad1898f783ce97a469f9d0ad`: CI, customer-hosted HTTP adapter, CodeQL, SBOM, RustSec and security-change watch all passed. This composes injected async services only; it is not production identity, PostgreSQL or telemetry verification.
- Enterprise PR #495 exact head `0311b0f83e6f320fbd80a0cf1c375f282fd3e725`: CI, CodeQL, SBOM, RustSec and security-change watch passed. Cryptographic negative-vector tests only.
- Enterprise PR #497 exact head `760c72758a9e3fe677b5e288ec19d257f8aac20d`: CI, CodeQL, SBOM, RustSec and security-change watch passed. Strict JSON shape validation only; it does not authenticate evidence artifacts.
- Enterprise PR #496 formatting correction commit `09d1c7b0cd2803d2e95a7ef1fe7620a995e292b2`: the previous exact-head adapter failure was traced to one extra blank line rejected by `cargo fmt --check`; no Rust behavior failure was reported. Fresh CI, adapter, CodeQL, SBOM and RustSec runs are in progress on this corrected head. Security-change watch passed. Do not transfer previous-head results.
- Public main remains `8049197557e5e0ea23995c8c553565735146d605`; Enterprise main remains `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`. No PR merged, no branch deleted, no release published.
- The main implementation blockers remain Public #120 command-specific runtime authorization/consent and complete receipt recovery coverage; Enterprise #90 production OIDC/JWKS adapter, PostgreSQL membership/tenant transaction composition, protected key custody and external rollback anchor. Remote worker dispatch remains disabled.
- No human or physical-device testing is authorized yet. Existing engineering scores remain below the required 7/10 threshold; exact-head automation does not substitute for independent review, real device validation or deployment evidence.


### Afternoon continuation — usability and exact-head regression correction — 15 December 2026

- Enterprise PR #498 `fix/operator-refresh-preserve-filters-20261215`, head `0365f0328bb48e275a171623f81d9d1a613a38e8`, base `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`: preserves the operator's local device search and trust/availability filters while live refresh clears stale rows, including when the request fails. The rows are still cleared immediately; only filter controls remain. A Node regression covers the in-flight and failed-refresh behavior. CI, CodeQL, SBOM, RustSec and security-change watch are queued; no pass claimed.
- Enterprise PR #496 follow-up: the corrected head `d2bf8d163174fc2ccb8ad6b151210dd45e03c189` fixes the negative-test fixtures to contain an actual tab and actual Unicode NBSP/EM-space escapes. The preceding attempt's adapter failure was a failing test fixture: it contained literal backslash sequences rather than whitespace, so the test did not exercise the intended input. The earlier Rust formatting issue is fixed. Fresh exact-head Enterprise CI, HTTP adapter, CodeQL, SBOM, RustSec and security watch are queued/in progress; no pass claimed yet.
- Public PR #629 latest head `20c8807f16a173009252ba94330da399b8ddee50`: a documentation-only wording correction clarifies that the plan graph reflects requested stages and does not claim to reduce current CPU/Ollama capability requirements. This new head requires fresh exact-head CI, Android, installer-size audit, CodeQL, SBOM and IPC parity; predecessor checks do not transfer. No pass claimed for the new head.
- Public PR #628 exact head `5499195fd9682123e6905c038f82f106959b0f0a` remains green across all applicable workflows including Android; it remains draft/unreviewed.
- Enterprise PR #498 is a console-only usability improvement and does not change live-data authority, identity, backend access, scheduling or dispatch.
- No PR merged, no branch deleted, no release published. Public and Enterprise main remain unchanged at `8049197557e5e0ea23995c8c553565735146d605` and `15bc729cf4fbe7e5fed61054310a74f7fe8c7393` respectively.


### Interrupted-work continuation — exact-head checks and validator hardening — 15 December 2026

- Public PR #629 latest head remains `20c8807f16a173009252ba94330da399b8ddee50`. Exact-head Rust core tests, Linux and macOS native tests, Rust lint, frontend build/dependency audit, workflow lint, Android native compatibility, CodeQL, SBOM, IPC policy manifest parity and security-change watch passed. Windows native tests and installer-size audit were still in progress at the last refresh. Unsigned preview installers were skipped by policy. No all-green claim yet.
- Enterprise PR #496 latest head remains `d2bf8d163174fc2ccb8ad6b151210dd45e03c189`. Customer-hosted PostgreSQL 16/17 isolation jobs, Linux/Windows policy tests, HTTP adapter, CodeQL, SBOM, RustSec and security-change watch passed. The macOS policy job was cancelled by the workflow runner; its targeted retry was accepted and remained queued. Therefore the overall CI workflow is not yet green. No behavior changes were made in this retry.
- Enterprise PR #498 latest head `7fc3d2663b650f138c56edfd5132703a2c973444`: adds preservation of local operator device filters during refresh, while clearing all stale/synthetic device records before each live request. Its first CI attempt exposed a stale static validator assertion expecting the former `clearOverview()` call rather than the new refresh-safe `clearOverview(true)` behavior. The validator now checks that demo mode is disabled, device records are cleared, and clearing occurs before the live fetch. A second validator run exposed an incorrect source delimiter in the new check; that delimiter was corrected. Fresh CI, CodeQL, SBOM, RustSec and security-watch workflows were started on this latest head; only the security watch had completed successfully at the last refresh. No full pass claimed.
- Enterprise PR #498 prior head `0365f0328bb48e275a171623f81d9d1a613a38e8` had PostgreSQL 16/17, SBOM, RustSec and CodeQL pass, but the policy-test matrix failed on the old validator assertion. Those predecessor results do not transfer to the corrected head.
- Enterprise PR #494 exact head `fecdd5a930abd598ad1898f783ce97a469f9d0ad` remains green across CI, HTTP adapter, CodeQL, SBOM, RustSec and security-change watch.
- No PR merged, no branch deleted, no release published. Public main remains `8049197557e5e0ea23995c8c553565735146d605`; Enterprise main remains `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`.
- The highest-value unresolved product gaps remain Public #120 command-specific runtime authorization/consent and updater receipt coverage, and Enterprise #90 production OIDC/JWKS, durable PostgreSQL tenant-scoped persistence, protected signing-key custody and external rollback anchoring. The Enterprise transaction boundary tests are transport/service abstractions and are not evidence of a deployed production database or identity provider.


### Parallel engineering continuation — 15 December 2026 (evening)

#### Enterprise AI — consent anchor read boundary

- Main baseline remains `15bc729cf4fbe7e5fed61054310a74f7fe8c7393`.
- Draft PR [#499](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/499), branch `fix/consent-anchor-bounded-read-20261215`, now includes:
  - bounded current-checkpoint reads using the existing five-second provider timeout;
  - tenant namespace and receipt metadata validation;
  - cryptographic verification before returning the opaque verified receipt;
  - a deterministic timeout/cancellation test proving that the pending provider future is dropped;
  - tenant-binding and invalid-namespace regression tests.
- Implementation commits: `21977b8710aec505a1419f053b1ff0c67da73f0c`, formatting correction `bf51848e281033b5f680b11147b23b6b894ec329`, timeout-specific regression `50dcd6976809fd1a304a87b7b2ef5aae570e1636`, formatting follow-up `639998c900c06967ac7f83d4ab078cd45171b46f`, and corrected Rustfmt layout `e35185469f05f137a0b4ab8dbb0b273731dee113`.
- At latest refresh, exact-head workflow runs are running on `e35185469f05f137a0b4ab8dbb0b273731dee113`: security-sensitive change watch passed; Enterprise CI, customer-hosted HTTP adapter, RustSec, SBOM and CodeQL were pending/in progress. At intermediate head `639998c900c06967ac7f83d4ab078cd45171b46f`, the adapter job failed only at `cargo fmt --check`; the log identified one return-type line-wrap difference in the new timeout test. That exact formatting was corrected in `e35185469f05f137a0b4ab8dbb0b273731dee113`. The corrected head has new checks queued/in progress; no full pass is claimed. Earlier all-six-green evidence belongs to predecessor head `bf51848e281033b5f680b11147b23b6b894ec329` and does not transfer to the timeout-test head.
- This remains a provider-neutral contract. No production external anchor, independent trust domain, production key provisioning/rotation or anti-rollback deployment is supplied by this PR. Keep draft and unmerged until the new exact-head workflows pass and review is complete.
- Enterprise PR [#494](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/494) remains draft/unmerged at `fecdd5a930abd598ad1898f783ce97a469f9d0ad`; its six workflows passed on that exact head. It composes operator overview and telemetry routes but does not itself provide production identity, database persistence or authenticated device-signature verification.
- Enterprise PR [#498](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/498) remains a separate operator filter-preservation usability change; it must not be treated as a production live-data workflow.
- Enterprise local `docs/MASTER_BACKLOG.md` still labels its reconciliation 27 November. Its P0/P1 requirements remain useful, but the timestamp and baseline are stale and require a later evidence refresh. Enterprise `docs/ENGINEERING-AUDIT-REGISTER.md` correctly points to this canonical cross-project register.

#### Public AI — active IPC and local workflow work

- Main baseline remains `8049197557e5e0ea23995c8c553565735146d605`.
- Exact-head current-main PR checks observed:
  - #623 `1b611f208c2704b055451a693cd80174256e648b`: CI, Android native compatibility, installer-size audit, CodeQL, SBOM, IPC policy parity and security watch passed.
  - #626 `16bf2b0c63b10a87e6e840267b14da6c021088dc`: CI, Android, installer-size audit, CodeQL, SBOM, IPC parity and security watch passed.
  - #627 `be8a577a163985b1207c34d715eeeab5c77e2b38`: CI, installer-size audit, CodeQL, SBOM and security watch passed.
  - #628 `5499195fd9682123e6905c038f82f106959b0f0a`: CI, Android, installer-size audit, CodeQL, SBOM and security watch passed.
  - #629 `20c8807f16a173009252ba94330da399b8ddee50`: CI, Android, installer-size audit, CodeQL, SBOM, IPC parity and security watch passed.
  - Unsigned preview installer workflows were skipped by policy; they are not counted as installer/device verification.
- PR #610, the broader native IPC policy/receipt audit, is still draft at head `b27f434b6c0c9111a3b750d7085a7a6b8d398590`, but its base `55d039ad3d4dea46909f29482e36c4e493e4ebdf` is stale relative to current main. Its green workflows do not establish merge readiness; rebase and re-run exact-head CI before integration. Current-main PRs #623, #626, #627, #628 and #629 are distinct scoped slices, not completion of issue #120.
- Public issue [#120](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/120) remains open. Universal command-level authorization, consent/scope enforcement and side-effect receipt coverage are not yet proven.
- Public issue [#542](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues/542) remains open for RustSec warnings/yanked dependencies. The connected GitHub interface did not expose Dependabot alert data; no zero-alert claim is made.

#### Cross-repository compatibility and verification limits

- The model/runtime inventory v2 schema remains byte-identical on both current main branches: blob `6f1d5a6dd3b70a4b5e78203a20a67b71ed35a489`.
- This is schema-file parity only; it does not prove authenticated cross-product transport, durable inventory ingestion or end-to-end scheduling compatibility.
- Neither product has a production release artifact or device-verified workflow established by this cycle. No PR was merged, no branch deleted, and remote execution remains disabled.
- Repository-native local builds/tests were not run in this environment. Hosted exact-head workflows are the available automated evidence. Production OIDC/JWKS, customer PostgreSQL, independently administered anchor service, protected key custody and physical Windows/macOS/Linux verification remain external dependencies.
- Branch-protection settings and Dependabot alert inventory could not be independently read through the connected GitHub interface.

#### Next ordered work

1. Finish exact-head CI and review for Enterprise #499; preserve its provider-neutral scope.
2. Implement production identity/tenant membership and a single durable PostgreSQL transaction boundary before claiming live control-plane readiness.
3. Bind authenticated telemetry, monotonic replay state, dual consent, capacity and reservation/lease state in one authoritative admission transaction.
4. Reconcile Public #610 onto current main only after reviewing the already-current #623/#626/#627/#628/#629 slices; complete #120's remaining command matrix and receipt gaps without duplicate implementations.
5. Continue Public #542 dependency triage with actual reverse-dependency paths and compatible platform migrations; do not suppress warnings.
6. Update Enterprise's stale local backlog and canonical evidence register in the next integration batch, using exact SHAs and keeping implementation, CI, integration and device status separate.

No human testing gate change is claimed. Both products remain below 7/10; remote worker dispatch remains disabled.


#### Enterprise #499 follow-up — formatter failure and corrected head — 15 December 2026

- The timeout-specific regression test was added in commit `50dcd6976809fd1a304a87b7b2ef5aae570e1636`.
- Exact-head CI on `639998c900c06967ac7f83d4ab078cd45171b46f` and then `e35185469f05f137a0b4ab8dbb0b273731dee113` failed only at the control-plane adapter's `cargo fmt --check`. The fetched job logs identified the same formatting issue: rustfmt requires the wrapped `read_current` return type's opening brace on a separate line.
- Corrected the signature layout in current PR #499 head `de5011a624b8c720442efba8747294a8ea82d863`. Fresh Enterprise CI, customer-hosted HTTP adapter, RustSec, SBOM, CodeQL and security-watch workflows have started on this exact SHA. At this register update they are pending; no pass is claimed.
- Earlier six-of-six success on `bf51848e281033b5f680b11147b23b6b894ec329` applies only to the earlier code without the new timeout-specific test. Keep PR #499 draft and unmerged until all required checks pass on `de5011a624b8c720442efba8747294a8ea82d863`.


#### Coordinated follow-up — current anchor verification rejection tests — 15 December 2026

- A parallel Enterprise workstream added a further regression in commit `f4825d89a838868cc40014b221f19247f110ed06` on the existing #499 branch. It proves that a cryptographically rejected receipt and a tenant-misbound current receipt never produce a verified proof.
- Current #499 head is now `f4825d89a838868cc40014b221f19247f110ed06`; it includes the bounded timeout/cancellation test and the unverified/misbound receipt rejection test. Do not report the previous `de5011a624b8c720442efba8747294a8ea82d863` head as current.
- At latest refresh, the current-head security-sensitive change watch passed; the control-plane adapter, RustSec, SBOM, CodeQL and Enterprise CI were still running. The latest CI job had not yet completed, so no exact-head all-green claim is made.
