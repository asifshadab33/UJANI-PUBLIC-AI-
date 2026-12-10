# UJANI deduplication and regression reconciliation — 7 December 2026

This is a supplemental evidence note for the canonical Engineering Audit & Implementation Register. It does not replace the register or change release status.

## Public AI

- Existing work reused: PR #592 / issue #120 already owns metadata-minimised receipts, receipt-slot reservation-before-mutation, history/cache ordering tests and cloud-dispatch ordering tests. Do not open a second receipt framework or duplicate the same helper.
- Existing work reused: PR #591 already owns the global peer-preview dispatch denial gate and handler-not-called regressions. It is not a substitute for the per-command authorization matrix in #120.
- Existing work reused: PR #590 / issue #70 already owns fail-closed PDF platform capability reporting and cancellation/deadline regression checks. Installed-device PDF and freeze/recovery tests remain external.
- Exact-head CI for #592 at a64c7ce6de1cd37a29e3f4f5dbe904002ecbf133: Rust core tests, Rust lint, Rust dependency audit, frontend dependency audit, TypeScript build, workflow lint, SBOM, Android compatibility, IPC policy/manifest parity, security-sensitive change watch and filesystem handle-race workflow passed. macOS/Linux/Windows native tests and installer-size audit were still running; Rust CodeQL analysis was still running while JS/TS CodeQL passed. No all-green claim.
- Remaining code-owned #120 work: enumerate unowned sensitive handlers and add runtime/helper-level negative tests for missing capability/consent, stale scope, cancellation and policy-store failure before side effects. Preserve existing receipt and dispatch helpers.

## Enterprise AI

- Existing work reused: PR #451 / issue #353 owns the provider-neutral async tenant transaction contract and fail-closed tests for expiry, tenant mismatch, cross-tenant payload, audit failure, timeout/cancellation and commit uncertainty. Do not create a second transaction abstraction.
- Exact-head CI for #451 at b9760067490bd563a88e9a780c9cb5cefbb1489c: Enterprise policy CI, PostgreSQL 16/17 tenant-isolation jobs, customer-hosted HTTP adapter tests/rustfmt/Clippy, Rust dependency security audit, CodeQL, SBOM and security-sensitive change watch passed.
- Production OIDC/JWKS verification, concrete PostgreSQL adapter/pool/repository composition, customer deployment, rollback-before-connection-reuse proof and independent key/anchor services remain unimplemented or externally dependent. Keep execution disabled.
- Documentation drift found in the shared model/runtime v2 contract: Public's producer-status section was absent from Enterprise's copy. PR #434 is the existing integration documentation branch; the missing section is being synchronised there rather than opening a duplicate integration PR.

## Cross-repository deduplication

- Shared task-contract v1 and model/runtime inventory v2 schema/vector artifacts remain the existing integration contracts. No third schema, duplicate runtime, or Public-to-Enterprise runtime dependency is justified.
- Public and Enterprise remain independently usable. Shared documentation describes semantics; it does not imply live transport or ingestion.
- No default branch changes, merges, releases, or remote-execution enablement are made by this note.



### Parallel implementation and regression refresh — 7 December 2026, late IST

- Public PR #593 exact head `df9afd379fd535efee1a4c39c7073ca907de59d1`: corrected stale receipt-checker operation marker to `file.import.selected`; upgraded root and desktop lockfiles to patched `serde_json 1.0.157`. IPC parity, CodeQL, SBOM, Android compatibility and security watch passed; main CI, installer-size and handle-race checks were queued at latest poll.
- Public PR #591 exact head `37aef1146c00bdc1a8a9c7e33f9645801eed0286`: classified `list_task_history` as `LocalMutation` because its implementation performs retention/migration writes; corrected the contradictory scoped-read test. IPC parity, SBOM and security watch passed; remaining exact-head workflows were pending/in progress. #120 remains open.
- Public PR #592 exact head `041fdf3749bdb0fba5430bb71bcb6e2fdab921fa`: Android build was blocked by Maven Central HTTP 429 fetching Kotlin 2.3.21 artifacts; other recorded required checks passed. Rerun Android; do not alter application source to mask a repository throttle.
- Public PR #594 exact head `f57495c3a8499e10ea28d21150e6a2b39643bf47`: CI, Android, installer-size, IPC parity, handle-race, SBOM, CodeQL and security watch passed; unsigned preview installer skipped by design. Draft/unmerged.
- Enterprise PR #455 exact head `80c39d2d85737ba91ba9fcadc269411757a8fa4d`: corrected tenant-context setup in PostgreSQL identity fixtures; kept migration 0024 and aligned comments; upgraded both root and control-plane lockfiles to `serde_json 1.0.157`. Fresh exact-head workflows queued; no passing database or RustSec result yet.
- Enterprise PR #451 exact head `ba9a9c41ab6b97f7fbd9bf628ae02a9869e00b79`: fixed rustfmt failure and upgraded both lockfiles. Fresh exact-head workflows queued; no green result yet.
- Enterprise RustSec still reports three allowed unmaintained warnings (`zbus_names`, `zvariant`, `zvariant_derive`) in the prior run; those have no fixed upgrade available. Confirm the new nested-lock run before deciding the two serde_json vulnerabilities are resolved.
- Keep PRs #447/#449 open until their reviews and ordered migration checks complete. Do not merge based on old-head CI. No production service, OIDC-provider, local PostgreSQL, physical-device or deployment verification is claimed.
