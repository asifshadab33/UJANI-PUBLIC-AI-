# Dependency advisory triage

**Snapshot:** 2026-11-30  
**Evidence:** Public dependency-fix PR #499. The RustSec workflow passed on the dependency-lockfile patch commit `ba80baf8fc973acc0df265e5ac4c1630eb240b71`. Subsequent commits in this PR change only this evidence documentation; the Cargo lockfiles and dependency graph are unchanged.

This register distinguishes a patched vulnerability from maintenance and soundness warnings. A successful `cargo audit` job does not mean every warning is risk-free.

## Current disposition

| Advisory / crate | Observed version | Classification | Disposition |
|---|---:|---|---|
| RUSTSEC-2026-0620 — `curve25519-dalek` | 5.0.0 before patch | A — vulnerability | Updated to 5.1.0 in PR #499. Keep the patch; do not suppress this advisory. |
| RUSTSEC-2024-0429 — `glib` | 0.18.5 | A — soundness review | Unsound advisory. Treat as a high-priority review item. Establish reverse dependency path, actual feature use and platform exposure before deciding on an upgrade. Do not classify as a harmless unmaintained warning. |
| RUSTSEC-2026-0543 — `chrono` | 0.4.45 | B candidate — unmaintained | Reverse dependency and actual API-use review pending. No ignore entry. |
| RUSTSEC-2024-0370 — `proc-macro-error` | 1.0.4 | B candidate — unmaintained | Reverse dependency and build-time usage review pending. No ignore entry. |
| RUSTSEC-2026-0192 — `ttf-parser` | 0.25.1 | B candidate — unmaintained | Reverse dependency, input exposure and feature-use review pending. No ignore entry. |
| RUSTSEC-2026-0371 — `zbus_names` | 3.0.0 | B candidate — unmaintained | Reverse dependency and platform-specific usage review pending. No ignore entry. |
| RUSTSEC-2026-0370 — `zvariant` | 4.2.0 | B candidate — unmaintained | Reverse dependency and platform-specific usage review pending. No ignore entry. |
| RUSTSEC-2026-0372 — `zvariant_derive` | 4.2.0 | B candidate — unmaintained | Reverse dependency and build/runtime usage review pending. No ignore entry. |

The RustSec workflow on the dependency-lockfile patch commit reported seven allowed warnings and no blocking vulnerability after the curve25519-dalek update. Later documentation-only commits do not change that dependency graph. The warning count is not an approval of the remaining advisories.

## Required next evidence

1. Run `cargo tree --locked -i <crate>` for every listed crate in each applicable Rust workspace/lockfile.
2. Record the complete reverse dependency chain, enabled feature path, target platform and whether the crate is compiled into release artifacts.
3. Review direct source use and the reachable input boundary. Build-time-only use must be demonstrated, not assumed.
4. For `glib` RUSTSEC-2024-0429, obtain the advisory details and affected API/use-path analysis before any temporary acceptance.
5. Prefer a compatible upstream patch or narrow dependency removal. Do not blindly upgrade GTK, Tauri, keyring or PDF dependency families.
6. Do not add `cargo audit ignore` entries until the path and exposure review is complete, an owner explicitly accepts the residual risk, and an expiry/review date is recorded.

## Audit commands

Run against **both** Public Rust lockfiles, not just the workspace root:

```sh
cargo audit --locked
cargo audit --file apps/desktop/src-tauri/Cargo.lock
cargo tree --locked -i glib
cargo tree --manifest-path apps/desktop/src-tauri/Cargo.toml --locked -i glib
```

Repeat the reverse-tree command for each warning crate and retain the command output with the review record.

## Release rule

A patched vulnerability is not interchangeable with an unmaintained warning. Any newly reported vulnerability or unsoundness advisory is escalated for review; CI must not be made green by blanket suppression. Pending warning-path analysis remains visible in release evidence.
