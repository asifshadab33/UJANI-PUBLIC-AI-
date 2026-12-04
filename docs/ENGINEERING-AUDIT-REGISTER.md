# UJANI Engineering Audit & Implementation Register

**Canonical cross-project register**  
**Last reconciled:** 3 December 2026  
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
| [PR #494](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/494) | Draft RustSec reverse-dependency diagnostics in CI. | Diagnostics only; 6 ahead / 46 behind current main; superseded by fresh consolidated PR #512. Keep open only until #512 passes, then close as superseded. |\n| [PR #512](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/512) | Consolidate #73/#494 into a reusable lockfile-aware RustSec diagnostic script and one CI integration. | New current-main PR; no dependency changes or advisory suppression. Exact-head CI not yet reported at last check. |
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
| [#416](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/416) | Correct OS key-custody documentation and independent security-review gates. | Documentation/gate correction; not provider integration. |\n| [#390](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/390) | Add domain-separated cache-partition key material, monotonic freshness contract, infrastructure profile definitions, component provenance validation and evidence-based host preflight contracts. | Merged 3 Dec 2026 as `dca5be15538777ff5fc775b81a5f35793819a9dd`. Pure policy/data contracts and tests only; not a live cache, installer, infrastructure scanner or privileged remediation engine. |\n| [#392](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/392) | Add administrator/operator help guide and offline Help & Support panel/navigation. | Merged 3 Dec 2026 as `3b6c0502df99b46646d74a3dab66821c8469a1e2`. Help/onboarding only; no live backend integration. |\n| [#397](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/397) | Update Dependabot CodeQL Actions group in the CodeQL workflow. | Merged 3 Dec 2026 as `c5731430ab8758b966cac056e12420f9277bbe11`; exact-head Enterprise CI, RustSec, CodeQL and security-watch checks passed. |\n| [#407](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/407) | Document the non-duplicating P0/P1 sequence for #353/#356 and first service-backed operator-console milestone. | Merged 3 Dec 2026 as `bf4b8f7574939ca75919129fbb59d7322921b95b`. Planning documentation only; no service implementation. |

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
| #494 | `main` | 6 ahead / 46 behind | `.github/workflows/ci.yml` | Draft diagnostic workflow, superseded by #512; close only after #512 passes. |\n| #512 | `main` | 2 ahead / 0 behind | `.github/workflows/ci.yml`, `scripts/report_rustsec_reverse_dependencies.sh` | Fresh consolidated diagnostics PR; exact-head checks pending. |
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
| #417 | `main` | 1 ahead / 4 behind | `docs/ENGINEERING-AUDIT-REGISTER.md` | Stale-base pointer PR; superseded by #418. |\n| #418 | `main` | 1 ahead / 0 behind | `docs/ENGINEERING-AUDIT-REGISTER.md` | Fresh-main pointer PR; CI pending; merge after Public #511. |\n| #419 | `main` | 1 ahead / 0 behind | `.github/workflows/sbom.yml` | Fresh-main SBOM workflow; both push-triggered SBOM generation and PR CI must pass; inspect artifact/checksum evidence. |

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
| 2026-12-03 | Initial consolidated cross-chat register created from prior audits, current repository documentation and issue/PR evidence. |\n| 2026-12-03 | Open-PR inventory refreshed: 13 Public AI and 8 Enterprise AI open PRs; table descriptions corrected/expanded to cover all currently open PRs. |\n| 2026-12-03 | Compared all 21 open PR heads to current main; recorded ahead/behind counts, unique diffs and stacked-base warnings in §5.1. |\n| 2026-12-03 | Opened Public PR #512 from current main to consolidate the overlapping #73/#494 RustSec diagnostic workflows; both older PRs marked superseded pending #512 CI. |\n| 2026-12-03 | Opened Enterprise PR #418 from current main to replace stale-base pointer PR #417; merge is gated on Public #511. |\n| 2026-12-03 | Opened Enterprise PR #419 from current main to consolidate the SBOM workflow from stacked PR #394; exact SBOM artifact validation required before merge. |
| 2026-12-03 | Public PR #510 merged at `7694916bed3b60f41e1320a6c17ebee76a686004`; corrected history-list IPC policy classification. Exact-head CI and named security/compatibility checks passed; unsigned preview installer job skipped by policy. |\n| 2026-12-03 | Enterprise PR #390 merged at `dca5be15538777ff5fc775b81a5f35793819a9dd`; added pure cache-partition/freshness and Infrastructure Shield profile/preflight contracts. |\n| 2026-12-03 | Enterprise PR #392 merged at `3b6c0502df99b46646d74a3dab66821c8469a1e2`; added operator help guide and offline help navigation. |\n| 2026-12-03 | Enterprise PR #407 merged at `bf4b8f7574939ca75919129fbb59d7322921b95b`; documented P0/P1 sequencing only. |\n| 2026-12-03 | Enterprise PR #397 merged at `c5731430ab8758b966cac056e12420f9277bbe11`; updated CodeQL Actions dependencies. Exact-head CI, RustSec, CodeQL and security-watch checks passed. |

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


---

## 11.9 Follow-up engineering refresh — 4 December 2026

This is the newest authoritative reconciliation. It supersedes earlier PR counts and check snapshots above while preserving those rows as historical evidence.

### Repository baselines

| Repository | Main SHA | Open PRs | Notes |
|---|---|---:|---|
| Public AI | `aa9f3c69fd9cdc6fd8e30e3ce6f10dd5c99e7d71` | 14 | Includes #517, #518, #519 and #520. Post-merge main workflows must be checked independently from merged PR heads. |
| Enterprise AI | `0d9f56d82108f092e8cb9f0b3d1855bb7193ab36` | 2 | #420 merged after exact-head validation; post-merge main CI is queued. |

### Newly merged Public changes

| PR | Merge SHA | Change | Exact-head evidence / boundary |
|---|---|---|---|
| [#516](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/516) | `18af21cdf2722bb0e3f1a7d7905dd7a697819d9f` | Updated this canonical register with the 4 Dec backlog, PR and evidence reconciliation. | Exact-head UJANI CI, CodeQL, Windows/macOS/Linux native tests, Rust/frontend dependency audits, Rust lint/tests, TypeScript build, installer-size and sensitive-change checks passed. Unsigned preview installers were skipped by workflow conditions. |
| [#515](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/515) | `aa9f3c69fd9cdc6fd8e30e3ce6f10dd5c99e7d71` | Reject fractional and unsafe integer memory/timestamp samples in model recommendation. | Exact-head Rust/native tests on Windows/macOS/Linux, Rust lint/tests, Rust/frontend dependency audits, TypeScript build, CodeQL and all three installer builds passed. Recommendation remains advisory; this does not implement model download or inference. |

### New work in progress

| PR | Head SHA | Scope | Status |
|---|---|---|---|
| [Public #517](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/517) | `f993a44ed08f65cc5f2ebda40ac72fd3bd04f9f5` | Extend the native-command security-map validator: an `external_data_transfer` classification must document native consent and approval before dispatch; adds negative/positive regression cases. | Final branch head is `f993a44ed08f65cc5f2ebda40ac72fd3bd04f9f5` after an additional fail-closed type check for malformed/null manifest metadata and a regression case. CodeQL, workflow CI and sensitive-change checks were queued at the latest refresh. Static audit guard only; does not replace runtime authorization or complete Public #120. |
| [Enterprise #420](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/420) | `c5595b8e4ac67afaba100802339ab417a43675af` | Snapshot envelope header validation now accepts only bounded visible-ASCII protocol tokens, rejecting control characters, DEL and Unicode lookalikes in addition to empty, overlong and CR/LF-containing values. | At head `c5595b8e4ac67afaba100802339ab417a43675af`, Ubuntu/Windows/macOS policy tests, PostgreSQL 16/17, adapter tests, SBOM and sensitive-change inspection passed. Rust analysis, RustSec and dependency-audit jobs were still running at the latest refresh. Visible-ASCII validation was added after the initial PR head; do not merge until every check on this exact head passes and security review is satisfied. No merge until all exact-head checks pass and the security review gate is satisfied. This does not add external anti-rollback or production key custody. |

### Updated priority state

- **Public #120:** continue command-by-command runtime authorization and denial-before-side-effect coverage. #517 adds a static manifest contract check only. The 16 still-generic source-mapped manifest entries and all remaining handler-level gaps must be reconciled against actual invoke handlers; do not mark #120 complete.
- **Public #70:** remains blocked on installed-package PDF/navigation/freeze/recovery evidence and platform isolation probes. Do not infer device reliability from hosted CI.
- **Public #173:** coordinated AES-GCM/rand/sysinfo migration remains blocked until one isolated compatibility plan and complete cross-platform build/test matrix are ready.
- **Enterprise #353/#90:** no authenticated production host, OIDC composition or transaction-bound service repository has been added. Existing router library remains a pre-alpha adapter.
- **Enterprise #356:** external independently administered monotonic checkpoint provider and recovery integration remain absent.
- **Enterprise #20:** trusted device lifecycle and authenticated lease service remain incomplete; no remote execution.
- **Enterprise #414:** dependency graph remediation remains separate from snapshot-header validation; no blanket advisory ignores or manual lockfile edits.

### Change log additions — 4 December 2026

| Date | Change |
|---|---|
| 2026-12-04 | Merged Public #516 at `18af21cdf2722bb0e3f1a7d7905dd7a697819d9f`; exact-head CI, CodeQL, native platform tests, audits and installer checks passed. |
| 2026-12-04 | Merged Public #515 at `aa9f3c69fd9cdc6fd8e30e3ce6f10dd5c99e7d71`; strict safe-integer validation and regression tests passed exact-head checks. |
| 2026-12-04 | Opened Public #517 for a semantic security-manifest rule requiring native consent and approval-before-dispatch for external transfers; exact-head CI queued. |
| 2026-12-04 | Extended Enterprise #420 to reject non-visible-ASCII snapshot format headers; exact-head cross-platform/security checks restarted. |
| 2026-12-04 | Reconciled current open PR counts to Public 11 and Enterprise 3. No branches deleted; no release or human-testing gate changed. |

| 2026-12-04 | Public #517 received a follow-up fail-closed type check for null/malformed manifest metadata; final head is `f993a44ed08f65cc5f2ebda40ac72fd3bd04f9f5`. |


### 11.10 Follow-up merge and reliability slice — 4 December 2026

| Item | Exact status |
|---|---|
| Enterprise [#420](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI/pull/420) | Merged at `0d9f56d82108f092e8cb9f0b3d1855bb7193ab36`. Final head `c5595b8e4ac67afaba100802339ab417a43675af` passed Windows/macOS/Linux policy tests, PostgreSQL 16/17 tenant isolation, control-plane adapter tests, Rust analysis, RustSec, dependency audit, CodeQL, SBOM and sensitive-change inspection. |
| Public [#517](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/517) | Final head `f993a44ed08f65cc5f2ebda40ac72fd3bd04f9f5`; Rust core tests, Rust lint, frontend audit, TypeScript build and workflow lint passed; native platform tests, installer builds and Rust analysis were still running. CodeQL returned neutral (not a failure); do not merge until all remaining required jobs complete. |
| Public [#519](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/519) | New fresh-main history hardening PR. Adds read-only disabled-history preflight before save receipt reservation/writable DB open, and a no-op for repeated disable on a fresh install. Adds two filesystem regression tests and source-order CI guards. Exact-head checks were queued at refresh. This extracts only unique changes from stale stacked #487; #513's already-merged list path is not duplicated. |
| Public [#518](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/518) | This register reconciliation PR; exact-head documentation CI was queued at refresh. |

### 11.11 Updated open-PR treatment

- Public open PR count is 13, including #517, #518 and #519. Existing stacked/stale PRs remain open until their unique diffs are fully reconciled; no branch is deleted.
- Enterprise open PR count is 2 after #420 merged: #399 remains a stale draft AES-GCM migration and #396 remains a documentation plan stacked on an old dependency branch. Neither is safe to merge without fresh-base reconciliation.
- The history remainder in #487 is not assumed wholly superseded by #513. Its unique save-disabled preflight and repeated-disable no-op were extracted into fresh-main PR #519; the old branch remains untouched pending a final diff/closure decision.

| Date | Change |
|---|---|
| 2026-12-04 | Merged Enterprise #420 at `0d9f56d82108f092e8cb9f0b3d1855bb7193ab36` after exact-head cross-platform, PostgreSQL, RustSec, CodeQL, SBOM and adapter checks passed. |
| 2026-12-04 | Opened Public #519 from fresh main to extract unique disabled-history save/repeated-disable no-write protections from stacked #487; exact-head CI queued. |


| [Public #520](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/pull/520) | Head `5c442c6f6ed527405fb740d5a6b6324607082542`. Adds a negative test that malformed, invalid-format and overlong cancellation task IDs are rejected before active/pending/finished registries change; the receipt/policy CI checker requires the regression. | Exact-head checks were queued at refresh. Test-only hardening of Public #120/#70; runtime behavior unchanged. |
| 2026-12-04 | Opened Public #520 for malformed cancellation-ID denial-before-registry-mutation coverage and a CI-required regression guard. |


### 11.12 CI retry note — 4 December 2026

Public #519's Android arm64 APK job failed during Gradle dependency resolution because Maven Central returned HTTP 429 for Kotlin Gradle plugin artifacts. The log does not show a Rust compile error or application source failure. The failed job was explicitly re-run (workflow run `47266068473`, attempt 2); the retry was queued at the latest refresh. Keep #519 unmerged until the retry and all other exact-head jobs complete. If the same rate-limit failure repeats, evaluate Gradle dependency caching/retry behavior in a separate CI-only change rather than weakening or skipping Android compatibility checks.
