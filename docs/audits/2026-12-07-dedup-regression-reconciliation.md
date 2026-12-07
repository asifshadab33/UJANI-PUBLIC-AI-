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
